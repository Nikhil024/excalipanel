//! Reads the C4 diagrams of Mermaid as a model. Other Mermaid is drawn as shapes, which `crate::mermaid` is for.
//!
//! What's read becomes the format of `exchange.rs`, with the names in the code as ids, so that a second diagram with the
//! same names is about the same things. Afterwards `views` puts them on diagrams.

use super::exchange::{FORMAT, FORMAT_VERSION};
use super::import::Issue;
use super::{Command, Diagram, Id, Kind, Level, Model, ObjectKind, Record, lay_out, plain_name};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

/// A longer text says more than fits below a name.
const LONGEST_CAPTION: usize = 160;
const MOST_LINES: usize = 20_000;

/// What reading the code came to.
#[derive(Debug, Default)]
pub struct C4 {
    /// The model, in the format for other programs.
    pub file: Value,
    /// Where the rows of it are in the code.
    pub lines: HashMap<String, usize>,
    pub issues: Vec<Issue>,
    /// What isn't read, but does no harm to leave out.
    pub notes: Vec<Issue>,
    pub views: Vec<View>,
}

/// One diagram in the code.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct View {
    pub title: String,
    pub level: Level,
    /// What it looks into, unless it's a domain or isn't said.
    pub scope: Option<String>,
    pub objects: Vec<String>,
    pub connections: Vec<String>,
}

/// The diagrams in a text with the numbers of their lines. If it has blocks of Mermaid these are it, and else all of it.
fn blocks(text: &str) -> Vec<Vec<(usize, &str)>> {
    let fence = |l: &str| {
        let l = l.trim_start();
        let rest = l.trim_start_matches(['`', '~']);
        (l.len() - rest.len() >= 3).then(|| rest.trim().to_lowercase())
    };
    let all = || text.lines().enumerate().map(|(i, l)| (i + 1, l));
    if !all().any(|(_, l)| fence(l).as_deref() == Some("mermaid")) {
        return vec![all().filter(|(_, l)| fence(l).is_none()).collect()];
    }
    let (mut out, mut inside, mut mine) = (vec![], false, false);
    for (n, l) in all() {
        match fence(l) {
            Some(what) => {
                mine = !inside && what == "mermaid";
                inside = !inside;
                if mine {
                    out.push(vec![]);
                }
            }
            None if mine => out.last_mut().expect("just added").push((n, l)),
            None => {}
        }
    }
    out
}

/// The first line of a diagram that says something, after what's in front of it.
fn first_line<'a>(block: &[(usize, &'a str)]) -> Option<(usize, &'a str)> {
    let mut in_front = false;
    block.iter().map(|(n, l)| (*n, l.trim())).find(|(_, l)| {
        in_front ^= *l == "---";
        !in_front && !l.is_empty() && *l != "---" && !l.starts_with("%%")
    })
}

fn starts(l: &str) -> Option<&str> {
    let word = l.split_whitespace().next()?;
    (word.starts_with("C4") && word[2..].chars().all(char::is_alphanumeric) && l.trim() == word).then_some(word)
}

fn is_c4_block(block: &[(usize, &str)]) -> bool {
    first_line(block).and_then(|(_, l)| starts(l)).is_some_and(|w| w.len() > 2)
}

/// Whether a text is a C4 diagram of Mermaid, or a document with one.
pub fn is_c4(text: &str) -> bool {
    text.contains("C4") && blocks(text).iter().any(|b| is_c4_block(b))
}

/// What's between the brackets of a line, with what follows them. Texts can be in quotes, and some have a name.
fn arguments(s: &str) -> Option<(Vec<String>, BTreeMap<String, String>, &str)> {
    let mut plain = vec![];
    let mut named = BTreeMap::new();
    let (mut now, mut key, mut quoted) = (String::new(), None::<String>, false);
    let mut some = false;
    let mut put = |now: &mut String, key: &mut Option<String>, was_quoted: bool| {
        let v = std::mem::take(now);
        let v = if was_quoted { v } else { v.trim().to_string() };
        match key.take() {
            Some(k) => drop(named.insert(k, v)),
            None => plain.push(v),
        }
    };
    let mut was_quoted = false;
    for (i, c) in s.char_indices() {
        match c {
            '"' => {
                if !quoted && !was_quoted {
                    now.clear();
                }
                quoted = !quoted;
                was_quoted = true;
                some = true;
            }
            c if quoted => now.push(c),
            ',' => {
                put(&mut now, &mut key, std::mem::take(&mut was_quoted));
                some = true;
            }
            ')' => {
                if some || !now.trim().is_empty() {
                    put(&mut now, &mut key, was_quoted);
                }
                return Some((plain, named, &s[i + 1..]));
            }
            '=' if key.is_none() && now.trim_start().starts_with('$') => key = Some(std::mem::take(&mut now).trim().to_string()),
            _ if was_quoted => {}
            c => now.push(c),
        }
    }
    None
}

/// What a word at the start of a line makes, and whether that's somebody else's.
fn element(word: &str) -> Option<(ObjectKind, bool)> {
    let (base, external) = word.strip_suffix("_Ext").map_or((word, false), |w| (w, true));
    let kind = match base {
        "Person" => ObjectKind::Actor,
        "System" | "SystemDb" | "SystemQueue" => ObjectKind::System,
        "Container" => ObjectKind::App,
        "ContainerDb" | "ContainerQueue" => ObjectKind::Store,
        "Component" | "ComponentDb" | "ComponentQueue" => ObjectKind::Component,
        _ => return None,
    };
    Some((kind, external))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Bound {
    Enterprise,
    System,
    Container,
    Other,
}

fn boundary(word: &str) -> Option<Bound> {
    Some(match word {
        "Enterprise_Boundary" => Bound::Enterprise,
        "System_Boundary" => Bound::System,
        "Container_Boundary" => Bound::Container,
        "Boundary" => Bound::Other,
        _ => return None,
    })
}

/// How a line leads: the ends as they are, turned around, or both ways.
fn relation(word: &str) -> Option<(bool, bool)> {
    let base = word.split('_').next()?;
    let known = matches!(word, "Rel" | "BiRel" | "Rel_Back" | "Rel_Neighbor" | "Rel_Back_Neighbor" | "BiRel_Neighbor")
        || matches!(base, "Rel" | "BiRel") && matches!(word.split_once('_').map(|w| w.1), Some("U" | "Up" | "D" | "Down" | "L" | "Left" | "R" | "Right"));
    known.then_some((word.starts_with("Rel_Back"), base == "BiRel"))
}

/// Says how something looks, or where it goes, which is up to the diagram here.
fn is_look(word: &str) -> bool {
    word.starts_with("Update") || word.starts_with("LAYOUT_") || word.starts_with("SHOW_") || word.starts_with("Lay_") || word.starts_with("Add") && word.ends_with("Tag")
}

#[derive(Clone, Debug, Default)]
struct Thing {
    name: String,
    kind: ObjectKind,
    external: bool,
    text: String,
    technology: String,
    link: String,
    parent: Option<String>,
    groups: Vec<String>,
    group_parent: Option<String>,
    line: usize,
    /// It was only named by a boundary, so its own line says more.
    slight: bool,
}

struct Opened {
    id: String,
    kind: Bound,
    line: usize,
}

struct Rel {
    id: String,
    from: String,
    to: String,
    name: String,
    technology: String,
    both: bool,
    line: usize,
}

/// Reads all diagrams in a text. `known` tells what the model has under a name already.
pub fn read_c4(text: &str, known: &dyn Fn(&str) -> Option<ObjectKind>) -> C4 {
    let mut out = C4::default();
    let mut lines: Vec<(usize, &str)> = vec![];
    // where each diagram of a document begins
    let mut begins: HashSet<usize> = HashSet::new();
    for b in blocks(text) {
        if is_c4_block(&b) {
            begins.extend(b.first().map(|l| l.0));
            lines.extend(b);
        } else if let Some((n, l)) = first_line(&b) {
            let word = l.split_whitespace().next().unwrap_or_default().to_string();
            out.notes.push(Issue { message: format!("This is a `{word}` and not C4, so it's passed over. It can be drawn as shapes."), path: word, line: Some(n) });
        }
    }
    let bad = |out: &mut C4, line: usize, what: &str, message: String| out.issues.push(Issue { path: what.into(), line: Some(line), message });
    if lines.len() > MOST_LINES {
        bad(&mut out, MOST_LINES, "", format!("It has more than {MOST_LINES} lines."));
        return out;
    }
    // what's in each boundary tells whether it's a system or only holds things together
    let mut holds: HashMap<String, HashSet<ObjectKind>> = HashMap::new();
    let mut said: HashMap<String, ObjectKind> = HashMap::new();
    let mut way: Vec<String> = vec![];
    let word_of = |l: &str| l.split(|c: char| !(c.is_alphanumeric() || c == '_')).next().unwrap_or_default().to_string();
    for (_, l) in &lines {
        let l = l.trim();
        let word = word_of(l);
        let id = l.get(word.len()..).and_then(|r| r.trim_start().strip_prefix('(')).and_then(arguments).and_then(|a| a.0.first().cloned());
        match (element(&word), boundary(&word), id) {
            (Some((k, _)), _, Some(id)) => {
                if let Some(b) = way.last() {
                    holds.entry(b.clone()).or_default().insert(k);
                }
                said.entry(id).or_insert(k);
            }
            (_, Some(b), Some(id)) => {
                if b == Bound::Container {
                    if let Some(p) = way.last() {
                        holds.entry(p.clone()).or_default().insert(ObjectKind::App);
                    }
                    said.entry(id.clone()).or_insert(ObjectKind::App);
                }
                way.push(id);
            }
            _ if l == "}" => drop(way.pop()),
            _ => {}
        }
    }
    let is_group = |id: &str, b: Bound| match b {
        Bound::Enterprise | Bound::Other => true,
        Bound::Container => false,
        Bound::System => {
            let inside = holds.get(id);
            let parts = inside.is_some_and(|h| h.iter().any(|k| k.fits_in(ObjectKind::System)));
            let whole = said.get(id).copied().or_else(|| known(id)) == Some(ObjectKind::System);
            !parts && !whole && inside.is_some_and(|h| !h.is_empty())
        }
    };

    let mut things: BTreeMap<String, Thing> = BTreeMap::new();
    let mut order: Vec<String> = vec![];
    let mut relations: Vec<Rel> = vec![];
    let mut views: Vec<View> = vec![];
    let mut open: Vec<Opened> = vec![];
    let mut in_front = false;
    // a diagram that isn't read is passed over up to the next one
    let mut passing = false;
    let mut front_title = String::new();
    for (n, l) in &lines {
        let n = *n;
        let l = l.trim();
        if begins.contains(&n) {
            in_front = false;
        }
        if l == "---" {
            in_front = !in_front;
            continue;
        }
        if in_front {
            if let Some(t) = l.strip_prefix("title:") {
                front_title = t.trim().trim_matches(['"', '\'']).to_string();
            }
            continue;
        }
        if l.is_empty() || l.starts_with("%%") {
            continue;
        }
        if let Some(kind) = starts(l) {
            if let Some(o) = open.first() {
                bad(&mut out, o.line, &o.id, "This boundary isn't closed.".into());
            }
            open.clear();
            let level = match kind {
                "C4Context" => Some(Level::Context),
                "C4Container" => Some(Level::App),
                "C4Component" => Some(Level::Component),
                _ => None,
            };
            passing = level.is_none();
            match level {
                Some(level) => views.push(View { title: std::mem::take(&mut front_title), level, ..Default::default() }),
                None => bad(&mut out, n, kind, format!("`{kind}` isn't read. Only C4Context, C4Container and C4Component are.")),
            }
            continue;
        }
        if passing {
            continue;
        }
        let Some(view) = views.last_mut() else {
            bad(&mut out, n, "", "It has to begin with C4Context, C4Container or C4Component.".into());
            return out;
        };
        if let Some(t) = l.strip_prefix("title").filter(|t| t.starts_with(char::is_whitespace)) {
            view.title = t.trim().to_string();
            continue;
        }
        if l == "}" {
            if open.pop().is_none() {
                bad(&mut out, n, "", "There's nothing open that this could close.".into());
            }
            continue;
        }
        let word = word_of(l);
        if is_look(&word) || ["accTitle", "accDescr", "direction"].contains(&&*word) {
            out.notes.push(Issue { path: word.clone(), line: Some(n), message: format!("`{word}` isn't read. How it looks is up to the diagram here.") });
            continue;
        }
        let what = (element(&word), boundary(&word), relation(&word));
        if what == (None, None, None) {
            let shown: String = if word.is_empty() { l.chars().take(40).collect() } else { word.clone() };
            bad(&mut out, n, &shown, format!("`{shown}` isn't known here."));
            continue;
        }
        let given = l[word.len()..].trim_start().strip_prefix('(').and_then(arguments);
        let Some((args, named, rest)) = given else {
            bad(&mut out, n, &word, "A closing bracket or a quote is missing.".into());
            continue;
        };
        let rest = rest.trim();
        let arg = |i: usize, name: &str| {
            let v = named.get(name).or_else(|| args.get(i)).cloned().unwrap_or_default();
            v.replace("<br/>", " ").replace("<br>", " ").replace("\\n", " ").split_whitespace().collect::<Vec<_>>().join(" ")
        };
        let opens = rest == "{";
        if !(rest.is_empty() || opens && what.1.is_some()) {
            bad(&mut out, n, &word, format!("`{}` can't be read here.", rest.chars().take(40).collect::<String>()));
            continue;
        }
        let id = arg(0, "$alias");
        if id.is_empty() {
            bad(&mut out, n, &word, "It has to have a name to refer to it by first.".into());
            continue;
        }
        if let Some((back, both)) = what.2 {
            let (mut from, mut to) = (id, arg(1, "$to"));
            if back {
                std::mem::swap(&mut from, &mut to);
            }
            if from.is_empty() || to.is_empty() {
                bad(&mut out, n, &word, "It has to say what it's between.".into());
                continue;
            }
            let (name, technology) = (arg(2, "$label"), arg(3, "$techn"));
            let id = format!("{from} -> {to}: {name}");
            if !relations.iter().any(|r| r.id == id) {
                relations.push(Rel { id: id.clone(), from, to, name, technology, both, line: n });
            }
            view.connections.push(id);
            continue;
        }
        let name = Some(arg(1, "$label")).filter(|s| !s.is_empty()).unwrap_or_else(|| id.clone());
        // the groups up to what it's part of, and that
        let groups: Vec<String> = open.iter().rev().take_while(|o| is_group(&o.id, o.kind)).take(1).map(|o| o.id.clone()).collect();
        let owner = open.iter().rev().find(|o| !is_group(&o.id, o.kind)).map(|o| o.id.clone());
        let mut t = Thing { name, line: n, link: named.get("$link").cloned().unwrap_or_default(), ..Default::default() };
        match what {
            (Some((kind, external)), ..) => {
                // what it's made with is only said of parts
                let parts = kind.depth() > 0;
                (t.kind, t.external) = (kind, external);
                t.technology = if parts { arg(2, "$techn") } else { String::new() };
                t.text = if parts { arg(3, "$descr") } else { arg(2, "$descr") };
                (t.parent, t.groups) = (owner.clone(), groups);
                if kind.depth() == 0 && owner.is_some() {
                    bad(&mut out, n, &id, format!("“{}” can't be in a system or a container.", t.name));
                    continue;
                }
            }
            (_, Some(b), _) => {
                if is_group(&id, b) {
                    t.kind = ObjectKind::Group;
                    t.group_parent = groups.first().cloned();
                } else {
                    t.kind = if b == Bound::System { ObjectKind::System } else { said.get(&id).copied().filter(|k| k.level_inside().is_some()).unwrap_or(ObjectKind::App) };
                    (t.parent, t.groups, t.slight) = (owner.filter(|_| b == Bound::Container), groups, true);
                    if view.scope.is_none() && view.level.depth() == t.kind.depth() + 1 {
                        view.scope = Some(id.clone());
                    }
                }
                if opens {
                    open.push(Opened { id: id.clone(), kind: b, line: n });
                }
            }
            _ => unreachable!("one of the three"),
        }
        // what's only around others there isn't a box of its own
        if !(t.slight && view.level != Level::Context) {
            view.objects.push(id.clone());
        }
        match things.get_mut(&id) {
            None => {
                order.push(id.clone());
                things.insert(id, t);
            }
            Some(was) if was.kind != t.kind => {
                let e = format!("“{id}” is {} in line {}, and something else here.", super::a(was.kind).to_lowercase(), was.line);
                bad(&mut out, n, &id, e);
            }
            Some(was) if plain_name(&was.name) != plain_name(&t.name) && !was.slight && !t.slight => {
                bad(&mut out, n, &id, format!("“{id}” is called “{}” in line {}, and “{}” here.", was.name, was.line, t.name));
            }
            Some(was) if t.parent.is_some() && was.parent.is_some() && t.parent != was.parent => {
                let place = |p: &Option<String>| p.clone().unwrap_or_default();
                bad(&mut out, n, &id, format!("“{id}” is in “{}” in line {}, and in “{}” here. If these are two things, give one of them another name.", place(&was.parent), was.line, place(&t.parent)));
            }
            Some(was) => {
                // the first one counts where both say something
                let mut note = |what: &str| out.notes.push(Issue { path: id.clone(), line: Some(n), message: format!("“{id}” has another {what} in line {}, so this one isn't read.", was.line) });
                for (a, b, what) in [(&was.text, &t.text, "description"), (&was.technology, &t.technology, "technology"), (&was.link, &t.link, "link")] {
                    if !a.is_empty() && !b.is_empty() && a != b {
                        note(what);
                    }
                }
                if was.group_parent.is_some() && t.group_parent.is_some() && was.group_parent != t.group_parent {
                    note("group around it");
                }
                // each of them can say something that the other doesn't
                if was.slight && !t.slight {
                    (was.name, was.external) = (t.name, t.external);
                }
                was.slight &= t.slight;
                let fill = |a: &mut String, b: String| if a.is_empty() { *a = b };
                fill(&mut was.text, t.text);
                fill(&mut was.technology, t.technology);
                fill(&mut was.link, t.link);
                was.parent = was.parent.take().or(t.parent);
                was.group_parent = was.group_parent.take().or(t.group_parent);
                was.groups.extend(t.groups.into_iter().filter(|g| !was.groups.contains(g)).collect::<Vec<_>>());
            }
        }
    }
    if let Some(o) = open.first() {
        bad(&mut out, o.line, &o.id, "This boundary isn't closed.".into());
    }
    for id in &order {
        let t = &things[id];
        if t.kind.depth() > 0 && t.kind != ObjectKind::Group && t.parent.is_none() && known(id).is_none() {
            let (what, inside) = if t.kind == ObjectKind::Component { ("Container_Boundary", "container") } else { ("System_Boundary", "system") };
            let e = format!("“{}” isn't in any {inside}. Put it in a {what}, or first import the diagram that shows what it's in.", t.name);
            bad(&mut out, t.line, id, e);
        }
    }
    for r in &relations {
        for end in [&r.from, &r.to] {
            if !things.contains_key(end) && known(end).is_none() {
                bad(&mut out, r.line, &r.id, format!("There's nothing called “{end}” in it."));
            }
        }
    }
    out.views = views;
    if out.issues.is_empty() {
        write_file(&mut out, &order, &things, &relations);
    }
    out
}

fn write_file(out: &mut C4, order: &[String], things: &BTreeMap<String, Thing>, relations: &[Rel]) {
    let mut technologies: BTreeMap<String, String> = BTreeMap::new();
    let mut used = |s: &str| -> Vec<String> {
        let names = s.split(',').map(str::trim).filter(|s| !s.is_empty());
        names.map(|n| { let id = format!("technology {}", plain_name(n)); technologies.entry(id.clone()).or_insert(n.into()); id }).collect()
    };
    let mut objects = vec![];
    for id in order {
        let t = &things[id];
        let mut o = json!({ "id": id, "name": t.name, "type": t.kind });
        let mut put = |k: &str, v: Value| o[k] = v;
        // only what's said, so that nothing else is taken away from what's there already
        if t.external {
            put("external", json!(true));
        }
        if let Some(p) = &t.parent {
            put("parent", json!(p));
        }
        if !t.text.is_empty() {
            put(if t.text.chars().count() > LONGEST_CAPTION { "description" } else { "caption" }, json!(t.text));
        }
        if !t.technology.is_empty() {
            put("technologies", json!(used(&t.technology)));
        }
        if !t.link.is_empty() {
            put("links", json!([{ "url": t.link }]));
        }
        if !t.groups.is_empty() {
            put("groups", json!(t.groups));
        }
        if let Some(g) = &t.group_parent {
            put("groupParent", json!(g));
        }
        out.lines.insert(format!("objects[{}]", objects.len()), t.line);
        objects.push(o);
    }
    let mut connections = vec![];
    for r in relations {
        let mut c = json!({ "id": r.id, "name": r.name, "from": r.from, "to": r.to, "direction": if r.both { "both" } else { "outgoing" } });
        if !r.technology.is_empty() {
            c["technologies"] = json!(used(&r.technology));
        }
        out.lines.insert(format!("connections[{}]", connections.len()), r.line);
        connections.push(c);
    }
    let technologies = technologies.into_iter().map(|(id, name)| {
        // those that the app knows come with their icon
        let known = super::technologies::CATALOG.iter().find(|k| plain_name(k.name) == plain_name(&name));
        known.map_or_else(|| json!({ "id": id, "name": name }), |k| json!({ "id": id, "name": name, "icon": k.key, "url": k.url, "description": k.about }))
    });
    let technologies: Vec<Value> = technologies.collect();
    out.file = json!({ "format": FORMAT, "version": FORMAT_VERSION, "technologies": technologies, "objects": objects, "connections": connections });
}

/// A diagram that's there or is to be made, with what goes on it.
struct Shown {
    diagram: Arc<Diagram>,
    is_new: bool,
    objects: Vec<Id>,
    connections: HashSet<Id>,
}

/// Which diagram each of them is, once all of it is in the model. One that has the same name and looks into the same is
/// taken for the same.
fn shown(m: &Model, views: &[View], new_id: &mut dyn FnMut() -> Id) -> Vec<Shown> {
    let objects: HashMap<&str, &Arc<super::Object>> =
        m.objects.values().filter(|o| o.kind != ObjectKind::Root).filter_map(|o| Some((o.external_id.as_deref()?, o))).collect();
    let connections: HashMap<&str, &Id> = m.connections.values().filter_map(|c| Some((c.external_id.as_deref()?, &c.id))).collect();
    let mut out: Vec<Shown> = vec![];
    for v in views {
        let ids: Vec<Id> = v.objects.iter().filter_map(|o| objects.get(o.as_str())).map(|o| o.id.clone()).collect();
        // without a boundary it's what most of its parts are in
        let parents = ids.iter().filter_map(|i| m.objects.get(i)?.parent.clone()).find(|p| m.objects.get(p).and_then(|p| p.kind.level_inside()) == Some(v.level));
        let scope = v.scope.as_deref().and_then(|s| objects.get(s)).map(|o| o.id.clone()).or(parents);
        let Some(scope) = scope.or_else(|| Some(m.domains.get(m.landscape.default_domain.as_ref()?)?.root.clone())) else { continue };
        let Some(level) = m.objects.get(&scope).and_then(|o| o.kind.level_inside()) else { continue };
        let of = m.objects.get(&scope).map(|o| if o.kind == ObjectKind::Root { m.name_of(Kind::Domain, &o.domain) } else { o.name.clone() }).unwrap_or_default();
        let name = if v.title.trim().is_empty() { of } else { v.title.split_whitespace().collect::<Vec<_>>().join(" ") };
        let above: HashSet<Id> = m.above(&scope).iter().map(|o| o.id.clone()).chain([scope.clone()]).collect();
        let fits = |id: &Id| m.objects.get(id).is_some_and(|o| o.kind.depth() <= level.depth()) && !above.contains(id);
        let ids = ids.into_iter().filter(fits);
        let lines = v.connections.iter().filter_map(|c| connections.get(c.as_str())).map(|c| (*c).clone());
        let same = |d: &Diagram| d.scope == scope && plain_name(&d.name) == plain_name(&name);
        // the next one in the code can be the same diagram
        if let Some(s) = out.iter_mut().find(|s| same(&s.diagram)) {
            s.objects.extend(ids);
            s.connections.extend(lines);
            continue;
        }
        let there = m.diagrams.values().find(|d| same(d)).cloned();
        let is_new = there.is_none();
        let diagram = there.unwrap_or_else(|| {
            let orders = m.diagrams.values().chain(out.iter().map(|s| &s.diagram)).filter(|d| d.scope == scope).map(|d| d.order + 1.0);
            let order = orders.fold(0.0, f64::max);
            Arc::new(Diagram { id: new_id(), name: name.clone(), level, scope: scope.clone(), order, ..Default::default() })
        });
        let (objects, connections) = (ids.collect(), lines.collect());
        out.push(Shown { diagram, is_new, objects, connections });
    }
    out
}

/// The name of each diagram, and whether it's new or gets something. Nothing is laid out for that.
pub fn views_told(m: &Model, views: &[View]) -> Vec<(String, Option<bool>)> {
    let one = |s: Shown| {
        let on: HashSet<&Id> = s.diagram.placements.values().map(|p| &p.object).collect();
        let gets = || {
            let drawn: HashSet<&Id> = s.diagram.edges.values().map(|e| &e.connection).collect();
            let all: HashSet<&Id> = on.iter().copied().chain(&s.objects).collect();
            // a line to what's inside of something isn't drawn by itself
            let line = |c: &Id| !drawn.contains(c) && m.connections.get(c).is_some_and(|c| all.contains(&c.from) && all.contains(&c.to));
            s.objects.iter().any(|o| !on.contains(o)) || s.connections.iter().any(line)
        };
        let what = if s.is_new { Some(true) } else { gets().then_some(false) };
        (s.diagram.name.clone(), what)
    };
    shown(m, views, &mut Id::new).into_iter().map(one).collect()
}

/// Puts what was read on diagrams, once it's in the model.
pub fn views_drawn(m: &Model, views: &[View], new_id: &mut dyn FnMut() -> Id) -> Vec<Command> {
    let mut out = vec![];
    for s in shown(m, views, new_id) {
        let more = lay_out(m, &s.diagram, &s.objects, &|c| s.connections.contains(&c.id), new_id);
        if !s.is_new {
            out.extend(more);
            continue;
        }
        // all at once, as each command on its own takes a copy of the diagram
        let mut d = Diagram::clone(&s.diagram);
        let mut rest = vec![];
        for c in more {
            match c {
                Command::Place { placement, .. } => drop(d.placements.insert(placement.id.clone(), placement)),
                Command::Show { edge, .. } => drop(d.edges.insert(edge.id.clone(), edge)),
                c => rest.push(c),
            }
        }
        out.push(Command::Put { record: Record::Diagram(Arc::new(d)) });
        out.extend(rest);
    }
    out
}
