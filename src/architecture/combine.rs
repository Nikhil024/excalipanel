//! Copies a landscape, on its own or into another one. Nothing in the copy leads back to where it's from.
//!
//! Decisions go along, as they say why things are as they are. What isn't copied: versions, drafts, the history, and whatever
//! this app doesn't know, as that could be comments or somebody's access.
//!
//! Only an example that has a past takes that along, see [`Project::of_today`].

use super::{Command, Domain, EdgeView, Id, Landscape, Link, Model, Object, Placement, Project, Record, Step, Style, plain_name, remap, tried, view};
use crate::model::Files;
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

/// Takes out what this app doesn't know, however deep it is.
fn forget_unknown(r: &mut Record) {
    fn links(l: &mut [Link]) {
        l.iter_mut().for_each(|l| l.extra.clear());
    }
    fn steps(l: &mut [Step]) {
        for s in l {
            s.extra.clear();
            for p in s.paths_mut().into_iter().flatten() {
                p.extra.clear();
                steps(&mut p.steps);
            }
        }
    }
    fn style(s: &mut Option<Style>) {
        s.iter_mut().for_each(|s| s.extra.clear());
    }
    fn lines(l: &mut BTreeMap<Id, EdgeView>) {
        for e in l.values_mut() {
            e.extra.retain(|k, _| view::OWN.contains(&k.as_str()));
            style(&mut e.style);
        }
    }
    fn places(l: &mut BTreeMap<Id, Placement>) {
        for p in l.values_mut() {
            p.extra.retain(|k, _| view::OWN.contains(&k.as_str()));
            style(&mut p.style);
            if let Some(i) = &mut p.inside {
                i.extra.clear();
                places(&mut i.placements);
                lines(&mut i.edges);
            }
        }
    }
    match r {
        Record::Object(o) if !o.links.is_empty() => links(&mut Arc::make_mut(o).links),
        Record::Connection(c) if !c.links.is_empty() => links(&mut Arc::make_mut(c).links),
        Record::Flow(f) => steps(&mut Arc::make_mut(f).steps),
        Record::Decision(d) => {
            let d = Arc::make_mut(d);
            links(&mut d.links);
            d.transitions.iter_mut().for_each(|t| t.extra.clear());
        }
        Record::Contract(c) if !c.servers.is_empty() => Arc::make_mut(c).servers.iter_mut().for_each(|a| a.extra.clear()),
        Record::Document(d) if !d.attachments.is_empty() => Arc::make_mut(d).attachments.values_mut().for_each(|a| a.extra.clear()),
        Record::Diagram(d) => {
            let d = Arc::make_mut(d);
            places(&mut d.placements);
            lines(&mut d.edges);
            d.camera.iter_mut().for_each(|c| c.extra.clear());
        }
        _ => {}
    }
}

/// All of a model as new records with new ids, to be put into another one. Its tags, technologies and teams are used
/// where they have the same names there. Gives the new id of each as well.
pub fn copied_into(target: &Model, source: &Model, new_id: &mut dyn FnMut() -> Id) -> (Vec<Command>, HashMap<Id, Id>) {
    // a diagram of the whole landscape is one of the other landscape then
    let mut ids: HashMap<Id, Id> = HashMap::from([(source.landscape.id.clone(), target.landscape.id.clone())]);
    let mut known: BTreeSet<Id> = BTreeSet::new();
    let mut environments: BTreeSet<String> = target.environments.values().map(|e| plain_name(&e.name)).collect();
    let later = target.environments.values().map(|e| e.order + 1.0).fold(0.0, f64::max);
    // these belong to nobody, so there's no use in having them twice
    for g in source.tag_groups.values() {
        if let Some(t) = target.tag_groups.values().find(|t| plain_name(&t.name) == plain_name(&g.name)) {
            ids.insert(g.id.clone(), t.id.clone());
            known.insert(g.id.clone());
        }
    }
    for s in source.tags.values() {
        let same = |t: &&Arc<super::Tag>| plain_name(&t.name) == plain_name(&s.name) && ids.get(&s.group) == Some(&t.group);
        if let Some(t) = target.tags.values().find(same) {
            ids.insert(s.id.clone(), t.id.clone());
            known.insert(s.id.clone());
        }
    }
    for s in source.technologies.values() {
        let same = |t: &&Arc<super::Technology>| plain_name(&t.name) == plain_name(&s.name) && t.custom == s.custom && t.icon == s.icon;
        if let Some(t) = target.technologies.values().find(same) {
            ids.insert(s.id.clone(), t.id.clone());
            known.insert(s.id.clone());
        }
    }
    for s in source.teams.values() {
        if let Some(t) = target.teams.values().find(|t| plain_name(&t.name) == plain_name(&s.name)) {
            ids.insert(s.id.clone(), t.id.clone());
            known.insert(s.id.clone());
        }
    }
    let mut records: Vec<Record> = vec![];
    macro_rules! all {
        ($($kind:ident $list:ident),*) => {
            $(for r in source.$list.values() {
                if !known.contains(&r.id) {
                    ids.insert(r.id.clone(), new_id());
                    let mut n = (**r).clone();
                    n.extra = Map::new();
                    let mut r = Record::$kind(Arc::new(n));
                    super::sever(source, &mut r);
                    forget_unknown(&mut r);
                    records.push(r);
                }
            })*
        };
    }
    all!(TagGroup tag_groups, Tag tags, Technology technologies, Team teams, Domain domains, Environment environments, Object objects, Connection connections);
    all!(DiagramGroup diagram_groups, Diagram diagrams, Flow flows, Decision decisions);
    all!(Contract contracts, Channel channels, Document documents);
    for d in source.diagrams.values() {
        let inside = d.placements.values().filter_map(|p| p.inside.as_ref());
        let folded = inside.flat_map(|i| i.placements.keys().chain(i.edges.keys()));
        for id in d.placements.keys().chain(d.edges.keys()).chain(folded) {
            ids.entry(id.clone()).or_insert_with(&mut *new_id);
        }
    }
    let (repositories, more) = repositories_for(target, source);
    let mut taken: BTreeSet<String> = target.domains.values().map(|d| plain_name(&d.name)).collect();
    let order = target.domains.values().map(|d| d.order + 1.0).fold(0.0, f64::max);
    let mut commands = vec![];
    for r in records {
        let mut r = r;
        remap(&mut r, &ids);
        if let Record::Object(o) = &mut r
            && !o.places.is_empty()
        {
            Arc::make_mut(o).places.iter_mut().for_each(|p| if let Some(n) = repositories.get(&p.repository) { p.repository = n.clone() });
        }
        if let Record::Decision(d) = &mut r {
            // they go on counting where the others are
            let before = source.decisions.values().filter(|s| (s.number, &s.id) < (d.number, &d.id) && ids.get(&s.id) != Some(&d.id)).count() as u32;
            Arc::make_mut(d).number = target.decisions.values().map(|d| d.number).max().unwrap_or(0) + 1 + before;
        }
        if let Record::Domain(d) = &mut r {
            let d: &mut Domain = Arc::make_mut(d);
            if taken.contains(&plain_name(&d.name)) {
                d.name = super::free_name(&d.name, |n| taken.contains(n));
            }
            d.order += order;
            taken.insert(plain_name(&d.name));
        }
        if let Record::Environment(e) = &mut r {
            let e = Arc::make_mut(e);
            if environments.contains(&plain_name(&e.name)) {
                e.name = super::free_name(&e.name, |n| environments.contains(n));
            }
            e.order += later;
            environments.insert(plain_name(&e.name));
        }
        commands.push(Command::Put { record: r });
    }
    commands.extend(more);
    ids.remove(&source.landscape.id);
    (commands, ids)
}

/// Which of its repositories another landscape has already, and what adds the others that something in there is in.
fn repositories_for(target: &Model, source: &Model) -> (HashMap<Id, Id>, Option<Command>) {
    let (mut same, mut more) = (HashMap::new(), Map::new());
    let used: BTreeSet<&Id> = source.objects.values().flat_map(|o| &o.places).map(|p| &p.repository).collect();
    for (id, r) in used.into_iter().filter_map(|id| Some((id, source.landscape.code.repositories.get(id)?))) {
        let there = super::code::repository_named(target, if r.url.is_empty() { &r.name } else { &r.url });
        match there {
            Some(t) => drop(same.insert(id.clone(), t)),
            None => drop(more.insert(id.clone(), serde_json::to_value(r).unwrap_or_default())),
        }
    }
    // one that has no id yet gets them along with all else that's of it
    let add = !more.is_empty() && !target.landscape.id.is_empty();
    let fields = || Map::from_iter([("code".to_string(), serde_json::json!({ "repositories": more }))]);
    let command = add.then(|| Command::Patch { kind: super::Kind::Landscape, id: target.landscape.id.clone(), fields: fields() });
    (same, command)
}

/// The images that a model shows and the files that are attached in it, whether they're there or not.
pub fn images_of(m: &Model) -> Vec<Id> {
    let drawn = m.diagrams.values().flat_map(|d| d.under.iter().chain(&d.drawing)).filter_map(|e| e.file_id.clone());
    let icons = m.technologies.values().filter(|t| t.custom).map(|t| t.icon.clone());
    drawn.chain(icons).chain(m.documents.values().flat_map(|d| d.attachments.keys().cloned())).collect()
}

/// What's left of a project that's to be shown to others, and what was changed for that.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Prepared {
    /// Texts and links that had something private in them.
    pub cleaned: usize,
    /// Teams that are the ones of the same name there.
    pub teams: usize,
    /// Locks that nobody there could open.
    pub unlocked: usize,
    pub versions: usize,
    pub drafts: usize,
    pub releases: usize,
    pub memories: usize,
}

/// Gets a project ready for a server. Its history stays here, with who did what, and so do paths, mail addresses and keys.
/// `teams` are those that there are already, which take the place of the ones with the same names. Records keep their ids, so that all in it
/// still fits together.
pub fn for_a_server(p: &Project, teams: &[super::Team], with_past: bool) -> Result<(Project, Prepared), super::Error> {
    let mut told = Prepared::default();
    let made = |m: &Model, told: &mut Prepared| -> Result<(Model, usize, usize), super::Error> {
        let mut m = clean(m, &mut told.cleaned)?;
        // where it was on this computer means nothing there
        m.contracts.values_mut().filter(|c| !c.file.is_empty()).for_each(|c| Arc::make_mut(c).file.clear());
        // who decided something is history as well
        for d in m.decisions.values_mut().filter(|d| !d.author.is_empty() || d.transitions.iter().any(|t| !t.author.is_empty())) {
            let d = Arc::make_mut(d);
            d.author.clear();
            d.transitions.iter_mut().for_each(|t| t.author.clear());
        }
        let same: std::collections::HashMap<Id, &super::Team> = m.teams.values().filter_map(|t| Some((t.id.clone(), teams.iter().find(|x| plain_name(&x.name) == plain_name(&t.name))?))).collect();
        if !m.landscape.rules.is_empty() {
            let ids = same.iter().map(|(old, new)| (old.clone(), new.id.clone())).collect();
            Arc::make_mut(&mut m.landscape).rules.values_mut().for_each(|r| r.remap(&ids));
        }
        for (old, new) in &same {
            m.teams.remove(old);
            m.teams.insert(new.id.clone(), Arc::new((*new).clone()));
        }
        let known: std::collections::HashSet<&Id> = teams.iter().map(|t| &t.id).collect();
        let mut unlocked = 0;
        for o in m.objects.values_mut() {
            let ours = o.teams.iter().any(|t| same.contains_key(t));
            let mut all: Vec<Id> = vec![];
            for t in o.teams.iter().map(|t| same.get(t).map_or(t, |s| &s.id)) {
                if !all.contains(t) {
                    all.push(t.clone());
                }
            }
            let shut = o.locked && !all.iter().any(|t| known.contains(t));
            if ours || shut {
                let o = Arc::make_mut(o);
                o.teams = all;
                o.locked &= !shut;
                unlocked += usize::from(shut);
            }
        }
        Ok((m, same.len(), unlocked))
    };
    fn text(s: &str, told: &mut Prepared) -> String {
        let c = super::redacted(s);
        told.cleaned += usize::from(c != s);
        c
    }
    let (model, same, unlocked) = made(&p.model, &mut told)?;
    let mut versions = vec![];
    for v in p.versions.iter().filter(|_| with_past) {
        let model = Arc::new(made(&v.model, &mut told)?.0);
        versions.push(super::Version { model, author: String::new(), name: text(&v.name, &mut told), notes: text(&v.notes, &mut told), extra: Default::default(), ..v.clone() });
    }
    let mut drafts = vec![];
    for d in p.drafts.iter().filter(|d| with_past && d.status == super::DraftStatus::InProgress) {
        let (base, model) = (Arc::new(made(&d.base, &mut told)?.0), made(&d.model, &mut told)?.0);
        let (name, description) = (text(&d.name, &mut told), text(&d.description, &mut told));
        drafts.push(super::Draft { base, model, author: String::new(), contributors: vec![], name, description, extra: Default::default(), ..d.clone() });
    }
    (told.teams, told.unlocked, told.versions, told.drafts) = (same, unlocked, versions.len(), drafts.len());
    let mut releases = vec![];
    for r in p.releases.iter().filter(|_| with_past) {
        let (notes, url, version) = (text(&r.notes, &mut told), text(&r.url, &mut told), text(&r.version, &mut told));
        releases.push(super::delivery::Release { notes, url: if url == r.url { url } else { String::new() }, version, author: String::new(), extra: Default::default(), ..r.clone() });
    }
    told.releases = releases.len();
    let mut memories = vec![];
    let graphs = (!p.memories.is_empty()).then(|| (super::Graph::new(&p.model), super::Graph::new(&model)));
    let now = graphs.as_ref().map(|(a, b)| (super::memory::Now::new(&p.model, a), super::memory::Now::new(&model, b)));
    for r in p.memories.iter().filter(|_| with_past) {
        // what was left out of what they're about isn't a change of that
        let about = r.about.iter().map(|s| now.as_ref().filter(|n| n.0.since(s).is_empty() && !s.print.is_empty()).and_then(|n| n.1.seen(&s.id)).unwrap_or_else(|| super::memory::Seen { name: super::redacted(&s.name), extra: Default::default(), ..s.clone() })).collect();
        let (title, body) = (text(&r.title, &mut told), text(&r.text, &mut told));
        memories.push(super::memory::Memory { title, text: body, about, author: String::new(), confirmed_by: String::new(), session: None, extra: Default::default(), ..r.clone() });
        // a server takes none that can't be, and so none is counted
        memories.pop_if(|r| super::memory::trouble(r).is_some());
    }
    told.memories = memories.len();
    let (looks, dashboards) = (p.looks.iter().map(|l| super::runs::Look { extra: Default::default(), ..l.clone() }).collect(), p.dashboards.iter().map(|d| super::dashboards::Dashboard { extra: Default::default(), ..d.clone() }).collect());
    let models = std::iter::once(&model).chain(versions.iter().map(|v| &*v.model)).chain(drafts.iter().flat_map(|d| [&*d.base, &d.model]));
    let mut files = Files::default();
    models.for_each(|m| files.extend(files_of(m, &p.files)));
    let out = Project { id: crate::model::new_id(), revision: p.revision, model, files, versions, drafts, journal: vec![], schedule: None, releases, memories, looks, dashboards, extra: Default::default() };
    Ok((out, told))
}

/// Without paths, addresses and keys in any of its texts. Ids aren't texts: they're made up at random, so one of them begins like a key now and
/// then, and nothing would find what it refers to any more.
fn clean(m: &Model, count: &mut usize) -> Result<Model, super::Error> {
    use std::collections::HashSet;
    fn is_id(s: &str) -> bool {
        s.len() == 21 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    }
    fn ids(v: &serde_json::Value, out: &mut HashSet<String>) {
        match v {
            serde_json::Value::Array(l) => l.iter().for_each(|v| ids(v, out)),
            serde_json::Value::Object(o) => {
                out.extend(o.get("id").and_then(|i| i.as_str()).filter(|i| is_id(i)).map(String::from));
                out.extend(o.get("groupIds").and_then(|g| g.as_array()).into_iter().flatten().filter_map(|g| g.as_str()).filter(|g| is_id(g)).map(String::from));
                // in these anybody can call something an id
                o.iter().filter(|(k, _)| !matches!(k.as_str(), "labels" | "extra" | "customData")).for_each(|(_, v)| ids(v, out));
            }
            _ => {}
        }
    }
    fn walk(v: &mut serde_json::Value, known: &HashSet<String>, count: &mut usize, of: &dyn Fn(&str) -> String) {
        match v {
            serde_json::Value::String(s) if !known.contains(s) => {
                let c = of(s);
                if c != *s {
                    *count += 1;
                    *s = c;
                }
            }
            serde_json::Value::Array(l) => l.iter_mut().for_each(|v| walk(v, known, count, of)),
            serde_json::Value::Object(o) => o.iter_mut().for_each(|(_, v)| walk(v, known, count, of)),
            _ => {}
        }
    }
    let before = *count;
    let mut v = serde_json::to_value(m).expect("a model is plain data");
    let mut known = HashSet::new();
    ids(&v, &mut known);
    // what's written in a language of its own has paths that aren't of this computer
    let mut source = vec![];
    for (list, fields) in [("contracts", &["text"][..]), ("channels", &["schema", "topic"])] {
        for (id, r) in v.get_mut(list).and_then(|l| l.as_object_mut()).into_iter().flatten() {
            for f in fields {
                if let Some(mut x) = r.as_object_mut().and_then(|r| r.remove(*f)) {
                    walk(&mut x, &known, count, &super::redacted_source);
                    source.push((list, id.clone(), *f, x));
                }
            }
        }
    }
    walk(&mut v, &known, count, &super::redacted);
    source.into_iter().for_each(|(list, id, f, x)| v[list][&id][f] = x);
    if *count == before {
        return Ok(m.clone());
    }
    // rather nothing than what's private
    let e = |_| super::Error { code: super::Code::InvalidField, message: "What's private couldn't be taken out of this project, so it isn't sent.".into(), id: String::new(), field: String::new() };
    serde_json::from_value(v).map_err(e)
}

/// The same out of those there are.
pub fn files_of(m: &Model, files: &Files) -> Files {
    images_of(m).into_iter().filter_map(|id| Some((id.clone(), files.get(&id)?.clone()))).collect()
}

impl Project {
    /// A landscape of its own with all that's in this one.
    pub fn duplicate(&self, name: &str, new_id: &mut dyn FnMut() -> Id, time: i64) -> Project {
        let empty = Model::default();
        let (mut commands, ids) = copied_into(&empty, &self.model, new_id);
        // the server tells the ids of a copy beforehand, so they're made in the order that `copied_into` has
        let id = new_id();
        for c in &mut commands {
            // what's of the whole landscape
            match c {
                Command::Put { record: Record::Diagram(d) } if d.scope == empty.landscape.id => Arc::make_mut(d).scope = id.clone(),
                Command::Put { record: Record::DiagramGroup(g) } if g.scope == empty.landscape.id => Arc::make_mut(g).scope = id.clone(),
                _ => {}
            }
        }
        let l = &self.model.landscape;
        let default_domain = l.default_domain.as_ref().and_then(|d| ids.get(d)).cloned();
        let landscape = Landscape {
            id,
            name: name.into(),
            description: l.description.clone(),
            words: l.words,
            checks: { let mut c = l.checks.clone(); c.remap(&ids); c },
            code: l.code.clone(),
            rules: { let mut r = l.rules.clone(); r.values_mut().for_each(|r| r.remap(&ids)); r },
            default_domain,
            created: time,
            updated: time,
            extra: Map::new(),
        };
        let model = Model { landscape: Arc::new(landscape), ..empty };
        let model = tried(&model, &commands, time).expect("the ids are new");
        let files = files_of(&model, &self.files);
        let own = new_id();
        let dashboards = self.dashboards.iter().map(|d| super::dashboards::remapped(d, &ids, new_id)).collect();
        Project { id: own, revision: 0, model, files, versions: vec![], drafts: vec![], journal: vec![], schedule: None, releases: vec![], memories: vec![], looks: vec![], dashboards, extra: Map::new() }
    }

    /// The same along with its past, for an example that has one: with ids of its own everywhere, and as if its last change
    /// had been made as long before `time` as it was before the newest thing in it. The ids in it have to be such as nothing else in it can be.
    pub fn of_today(&self, new_id: &mut dyn FnMut() -> Id, time: i64) -> Project {
        let mut v = serde_json::to_value(self).expect("it's all JSON");
        let mut ids = HashMap::new();
        found(&v, &mut |key, v| {
            if let ("id", Value::String(s)) = (key, v) {
                ids.entry(s.clone()).or_insert_with(&mut *new_id);
            }
        });
        let mut last = 0;
        found(&v, &mut |key, v| {
            if TIMES.contains(&key) {
                last = last.max(v.as_i64().unwrap_or(0));
            }
        });
        renewed(&mut v, &ids, time - last);
        serde_json::from_value(v).expect("it has the same shape")
    }
}

/// The names of what's a time, in milliseconds.
const TIMES: [&str; 6] = ["created", "updated", "time", "back", "committed", "confirmed"];

/// Tells of everything that has a name in there.
fn found<'a>(v: &'a Value, tell: &mut dyn FnMut(&'a str, &'a Value)) {
    match v {
        Value::Object(m) => m.iter().for_each(|(k, v)| {
            tell(k, v);
            found(v, tell);
        }),
        Value::Array(l) => l.iter().for_each(|v| found(v, tell)),
        _ => {}
    }
}

/// Other ids wherever they stand, and all times later by so much.
fn renewed(v: &mut Value, ids: &HashMap<String, Id>, later: i64) {
    let day = |d: &str| chrono::NaiveDate::parse_from_str(d, "%Y-%m-%d").ok().and_then(|d| d.checked_add_signed(chrono::TimeDelta::try_milliseconds(later)?)).map(|d| d.format("%Y-%m-%d").to_string());
    match v {
        Value::String(s) => {
            match ids.get(s) {
                Some(new) => *s = new.clone(),
                None => super::mentions::remap(s, ids),
            }
        }
        Value::Array(l) => l.iter_mut().for_each(|v| renewed(v, ids, later)),
        Value::Object(m) => {
            for (k, mut v) in std::mem::take(m) {
                match (&*k, &v) {
                    (k, Value::Number(n)) if TIMES.contains(&k) => v = n.as_i64().filter(|t| *t > 0).map_or(0, |t| t + later).into(),
                    ("date", Value::String(d)) => {
                        if let Some(d) = day(d) {
                            v = d.into();
                        }
                    }
                    // numbers that are kept by the day
                    ("days", Value::Object(l)) => v = Value::Object(l.iter().map(|(d, x)| (day(d).unwrap_or_else(|| d.clone()), x.clone())).collect()),
                    _ => renewed(&mut v, ids, later),
                }
                // some have an id after what it's about, such as `ring:…`
                let part = |s: &str| ids.get(s).cloned().unwrap_or_else(|| s.into());
                let k = if k.contains(':') { k.split(':').map(part).collect::<Vec<_>>().join(":") } else { part(&k) };
                m.insert(k, v);
            }
        }
        _ => {}
    }
}

/// How much there is in a model, or in one domain of it: objects, connections and diagrams.
pub fn amounts(m: &Model, domain: Option<&str>) -> [usize; 3] {
    let in_domain = |o: &Object| domain.is_none_or(|d| o.domain == d);
    let object = |id: &Id| m.objects.get(id).is_some_and(|o| in_domain(o));
    [
        m.objects.values().filter(|o| o.parent.is_some() && !o.kind.is_deployed() && in_domain(o)).count(),
        m.connections.values().filter(|c| object(&c.from) || object(&c.to)).count(),
        m.diagrams.values().filter(|d| domain.is_none() || object(&d.scope)).count(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::architecture::{Object, ObjectKind};

    /// Ids are random, so some look like a key. Nothing may get lost by that, and a key in a text still has to go.
    #[test]
    fn an_id_that_looks_like_a_key_stays() {
        let mut p = crate::architecture_ui::example();
        let old = p.model.objects.values().find(|o| o.name == "Shop").unwrap().id.clone();
        let (odd, key) = ("rk_4fGh7Kq2Lm9Np3Rs5T", "rk_live4fGh7Kq2Lm9Np3Rs5TzzQ");
        assert!(odd.len() == 21 && super::super::redacted(odd) != odd, "it's taken for one");
        let text = serde_json::to_string(&p.model).unwrap().replace(&old, odd);
        p.model = serde_json::from_str(&text).unwrap();
        Arc::make_mut(p.model.objects.get_mut(odd).unwrap()).description = format!("The key is {key} for now");
        assert!(p.model.problems().is_empty());
        let (sent, told) = for_a_server(&p, &[], false).unwrap();
        assert!(sent.model.problems().is_empty() && told.cleaned >= 1);
        assert_eq!(sent.model.objects[odd].name, "Shop");
        assert!(!sent.model.objects[odd].description.contains(key));
        let parts = |m: &Model| m.objects.values().filter(|o: &&Arc<Object>| o.kind != ObjectKind::Root && o.parent.as_deref() == Some(odd)).count();
        assert!(parts(&sent.model) > 0 && parts(&sent.model) == parts(&p.model));
    }
}
