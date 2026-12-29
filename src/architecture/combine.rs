//! Copies a landscape, on its own or into another one. Nothing in the copy leads back to where it's from.
//!
//! Decisions go along, as they say why things are as they are. What isn't copied: versions, drafts, the history, and whatever
//! this app doesn't know, as that could be comments or somebody's access.

use super::{Command, Domain, EdgeView, Id, Landscape, Link, Model, Object, Placement, Project, Record, Step, Style, plain_name, remap, tried, view};
use crate::model::Files;
use serde_json::Map;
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
    let mut ids: HashMap<Id, Id> = HashMap::new();
    let mut known: BTreeSet<Id> = BTreeSet::new();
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
    all!(TagGroup tag_groups, Tag tags, Technology technologies, Team teams, Domain domains, Object objects, Connection connections);
    all!(DiagramGroup diagram_groups, Diagram diagrams, Flow flows, Decision decisions);
    for d in source.diagrams.values() {
        let inside = d.placements.values().filter_map(|p| p.inside.as_ref());
        let folded = inside.flat_map(|i| i.placements.keys().chain(i.edges.keys()));
        for id in d.placements.keys().chain(d.edges.keys()).chain(folded) {
            ids.entry(id.clone()).or_insert_with(&mut *new_id);
        }
    }
    let mut taken: BTreeSet<String> = target.domains.values().map(|d| plain_name(&d.name)).collect();
    let order = target.domains.values().map(|d| d.order + 1.0).fold(0.0, f64::max);
    let mut commands = vec![];
    for r in records {
        let mut r = r;
        remap(&mut r, &ids);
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
        commands.push(Command::Put { record: r });
    }
    (commands, ids)
}

/// The images that a model shows, out of those there are.
pub fn files_of(m: &Model, files: &Files) -> Files {
    let drawn = m.diagrams.values().flat_map(|d| d.under.iter().chain(&d.drawing)).filter_map(|e| e.file_id.clone());
    let icons = m.technologies.values().filter(|t| t.custom).map(|t| t.icon.clone());
    drawn.chain(icons).filter_map(|id| Some((id.clone(), files.get(&id)?.clone()))).collect()
}

impl Project {
    /// A landscape of its own with all that's in this one.
    pub fn duplicate(&self, name: &str, new_id: &mut dyn FnMut() -> Id, time: i64) -> Project {
        let empty = Model::default();
        let (commands, ids) = copied_into(&empty, &self.model, new_id);
        let l = &self.model.landscape;
        let default_domain = l.default_domain.as_ref().and_then(|d| ids.get(d)).cloned();
        let landscape = Landscape {
            id: new_id(),
            name: name.into(),
            description: l.description.clone(),
            default_domain,
            created: time,
            updated: time,
            extra: Map::new(),
        };
        let model = Model { landscape: Arc::new(landscape), ..empty };
        let model = tried(&model, &commands, time).expect("the ids are new");
        let files = files_of(&model, &self.files);
        Project { id: new_id(), revision: 0, model, files, versions: vec![], drafts: vec![], journal: vec![], schedule: None, extra: Map::new() }
    }
}

/// How much there is in a model, or in one domain of it: objects, connections and diagrams.
pub fn amounts(m: &Model, domain: Option<&str>) -> [usize; 3] {
    let in_domain = |o: &Object| domain.is_none_or(|d| o.domain == d);
    let object = |id: &Id| m.objects.get(id).is_some_and(|o| in_domain(o));
    [
        m.objects.values().filter(|o| o.parent.is_some() && in_domain(o)).count(),
        m.connections.values().filter(|c| object(&c.from) || object(&c.to)).count(),
        m.diagrams.values().filter(|d| object(&d.scope)).count(),
    ]
}
