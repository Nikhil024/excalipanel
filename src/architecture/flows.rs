//! Flows: changing their steps, numbering them, what's wrong with them, what they show, and playing them back.
//!
//! The steps of a flow are a tree, as some have paths with steps of their own. All here goes by the ids of steps and
//! paths. A change is made in a list of steps, whole or not at all, which then becomes one `patch` of the flow.

use super::{Diagram, Direction, Flow, Id, Kind, MAX_PATH_DEPTH, Model, Path, Step, StepKind};
use crate::model::new_id;
use std::collections::{BTreeMap, BTreeSet};

/// Where a step goes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Place {
    Before(Id),
    After(Id),
    /// After the last step of a path, or of the flow itself.
    End(Option<Id>),
}

impl Step {
    pub fn new(kind: StepKind) -> Step {
        Step { id: new_id(), title: String::new(), detail: String::new(), kind, extra: Default::default() }
    }

    /// None for the kinds that don't have any.
    pub fn paths(&self) -> &[Path] {
        match &self.kind {
            StepKind::Alternate { paths } | StepKind::Parallel { paths } => paths,
            _ => &[],
        }
    }

    pub fn paths_mut(&mut self) -> Option<&mut Vec<Path>> {
        match &mut self.kind {
            StepKind::Alternate { paths } | StepKind::Parallel { paths } => Some(paths),
            _ => None,
        }
    }

    pub fn has_paths(&self) -> bool {
        matches!(self.kind, StepKind::Alternate { .. } | StepKind::Parallel { .. })
    }
}

// --------------------------------------------------------------- finding

/// The way to a list of steps: a step and one of its paths, again and again.
type Way = Vec<(usize, usize)>;

fn find(steps: &[Step], id: &str) -> Option<(Way, usize)> {
    if let Some(i) = steps.iter().position(|s| s.id == id) {
        return Some((vec![], i));
    }
    let inside = |(i, s): (usize, &Step)| {
        s.paths().iter().enumerate().find_map(|(j, p)| {
            let (mut way, at) = find(&p.steps, id)?;
            way.insert(0, (i, j));
            Some((way, at))
        })
    };
    steps.iter().enumerate().find_map(inside)
}

/// The way to the step that has a path, and the path's place there.
fn find_path(steps: &[Step], id: &str) -> Option<(Way, usize, usize)> {
    steps.iter().enumerate().find_map(|(i, s)| {
        s.paths().iter().enumerate().find_map(|(j, p)| {
            if p.id == id {
                return Some((vec![], i, j));
            }
            let (mut way, at, path) = find_path(&p.steps, id)?;
            way.insert(0, (i, j));
            Some((way, at, path))
        })
    })
}

fn list<'a>(steps: &'a [Step], way: &[(usize, usize)]) -> &'a [Step] {
    way.iter().fold(steps, |l, (i, j)| &l[*i].paths()[*j].steps)
}

fn list_mut<'a>(steps: &'a mut Vec<Step>, way: &[(usize, usize)]) -> &'a mut Vec<Step> {
    way.iter().fold(steps, |l, (i, j)| &mut l[*i].paths_mut().expect("it was found there")[*j].steps)
}

pub fn step<'a>(steps: &'a [Step], id: &str) -> Option<&'a Step> {
    let (way, i) = find(steps, id)?;
    Some(&list(steps, &way)[i])
}

pub fn step_mut<'a>(steps: &'a mut Vec<Step>, id: &str) -> Option<&'a mut Step> {
    let (way, i) = find(steps, id)?;
    Some(&mut list_mut(steps, &way)[i])
}

pub fn path<'a>(steps: &'a [Step], id: &str) -> Option<&'a Path> {
    let (way, i, j) = find_path(steps, id)?;
    Some(&list(steps, &way)[i].paths()[j])
}

pub fn path_mut<'a>(steps: &'a mut Vec<Step>, id: &str) -> Option<&'a mut Path> {
    let (way, i, j) = find_path(steps, id)?;
    list_mut(steps, &way)[i].paths_mut().map(|p| &mut p[j])
}

/// The steps with paths that a step is inside of, each with the path it's on. The outermost comes first.
pub fn around<'a>(steps: &'a [Step], id: &str) -> Vec<(&'a Step, &'a Path)> {
    let Some((way, _)) = find(steps, id) else { return vec![] };
    let mut l = steps;
    way.iter()
        .map(|(i, j)| {
            let (s, p) = (&l[*i], &l[*i].paths()[*j]);
            l = &p.steps;
            (s, p)
        })
        .collect()
}

/// All steps in the order they're told, with those on paths after the step that has the paths.
pub fn all(steps: &[Step]) -> Vec<&Step> {
    let mut out = vec![];
    for s in steps {
        out.push(s);
        s.paths().iter().for_each(|p| out.extend(all(&p.steps)));
    }
    out
}

/// How deep the paths are nested.
pub fn depth(steps: &[Step]) -> usize {
    steps.iter().flat_map(Step::paths).map(|p| 1 + depth(&p.steps)).max().unwrap_or(0)
}

/// What steps and paths are called by where they are: 3 is a step, 3a one of its paths, and 3a.1 the first step on it.
pub fn numbers(steps: &[Step]) -> BTreeMap<Id, String> {
    fn number(steps: &[Step], before: &str, out: &mut BTreeMap<Id, String>) {
        for (i, s) in steps.iter().enumerate() {
            let n = format!("{before}{}", i + 1);
            for (j, p) in s.paths().iter().enumerate() {
                let letter = format!("{n}{}", letters(j));
                number(&p.steps, &format!("{letter}."), out);
                out.insert(p.id.clone(), letter);
            }
            out.insert(s.id.clone(), n);
        }
    }
    let mut out = BTreeMap::new();
    number(steps, "", &mut out);
    out
}

/// a to z, then aa and so on.
fn letters(mut i: usize) -> String {
    let mut s = String::new();
    loop {
        s.insert(0, (b'a' + (i % 26) as u8) as char);
        if i < 26 {
            return s;
        }
        i = i / 26 - 1;
    }
}

// -------------------------------------------------------------- changing

/// Makes a change unless it isn't possible, or the paths would be nested too deep.
fn change<R>(steps: &mut Vec<Step>, f: impl FnOnce(&mut Vec<Step>) -> Option<R>) -> Option<R> {
    let mut new = steps.clone();
    let done = f(&mut new)?;
    if depth(&new) > MAX_PATH_DEPTH {
        return None;
    }
    *steps = new;
    Some(done)
}

pub fn insert(steps: &mut Vec<Step>, place: &Place, new: Step) -> bool {
    let put = |all: &mut Vec<Step>| {
        let (l, at) = match place {
            Place::Before(id) | Place::After(id) => {
                let (way, i) = find(all, id)?;
                (list_mut(all, &way), i + usize::from(matches!(place, Place::After(_))))
            }
            Place::End(None) => {
                let n = all.len();
                (all, n)
            }
            Place::End(Some(id)) => {
                let l = &mut path_mut(all, id)?.steps;
                let n = l.len();
                (l, n)
            }
        };
        l.insert(at, new);
        Some(())
    };
    change(steps, put).is_some()
}

pub fn remove(steps: &mut Vec<Step>, id: &str) -> Option<Step> {
    let (way, i) = find(steps, id)?;
    Some(list_mut(steps, &way).remove(i))
}

/// Moves a step with all that's on its paths, also onto a path or out of it. It can't go inside itself.
pub fn shift(steps: &mut Vec<Step>, id: &str, place: &Place) -> bool {
    let before = steps.clone();
    let done = change(steps, |all| {
        let s = remove(all, id)?;
        insert(all, place, s).then_some(())
    });
    done.is_some() && *steps != before
}

/// Where a step gets by going up or down by one. From the end of a path that's out of it.
pub fn beside(steps: &[Step], id: &str, up: bool) -> Option<Place> {
    let (way, i) = find(steps, id)?;
    let l = list(steps, &way);
    let next = if up { i.checked_sub(1) } else { Some(i + 1) }.and_then(|n| l.get(n));
    let to = match next {
        Some(s) => s.id.clone(),
        None => around(steps, id).last()?.0.id.clone(),
    };
    Some(if up { Place::Before(to) } else { Place::After(to) })
}

/// The same step with new ids. What it was about and is no longer there has to be chosen again, as nothing new may lead
/// nowhere.
pub fn renewed(m: &Model, s: &Step) -> Step {
    let mut s = Step { id: new_id(), ..s.clone() };
    sever(m, &mut s);
    if let Some(l) = s.paths_mut() {
        l.iter_mut().for_each(|p| *p = renewed_path(m, p));
    }
    s
}

/// Has a step be about nothing where that's no longer there, on its paths as well.
pub(super) fn sever(m: &Model, s: &mut Step) {
    let there = |kind: Kind, id: &mut Option<Id>| {
        if id.as_ref().is_some_and(|i| m.get(kind, i).is_none()) {
            *id = None;
        }
    };
    match &mut s.kind {
        StepKind::Process { object } => there(Kind::Object, object),
        StepKind::Message { connection, from, to, .. } => {
            there(Kind::Connection, connection);
            there(Kind::Object, from);
            there(Kind::Object, to);
        }
        StepKind::Subflow { flow } => there(Kind::Flow, flow),
        StepKind::Alternate { paths } | StepKind::Parallel { paths } => {
            paths.iter_mut().flat_map(|p| &mut p.steps).for_each(|s| sever(m, s));
        }
        StepKind::Introduction | StepKind::Information | StepKind::Conclusion => {}
    }
}

fn renewed_path(m: &Model, p: &Path) -> Path {
    Path { id: new_id(), steps: p.steps.iter().map(|s| renewed(m, s)).collect(), ..p.clone() }
}

/// Puts a copy of a step after it, and gives the id of that.
pub fn duplicate(m: &Model, steps: &mut Vec<Step>, id: &str) -> Option<Id> {
    let new = renewed(m, step(steps, id)?);
    let made = new.id.clone();
    insert(steps, &Place::After(id.into()), new).then_some(made)
}

/// A flow with all of its steps, about the same things of the model, that has nothing else to do with the first one.
pub fn copy(m: &Model, f: &Flow, name: &str) -> Flow {
    let steps = f.steps.iter().map(|s| renewed(m, s)).collect();
    Flow { id: new_id(), name: name.into(), steps, created: 0, updated: 0, ..f.clone() }
}

fn new_path() -> Path {
    Path { id: new_id(), ..Default::default() }
}

/// Puts a step on the first of two paths, and gives the id of the step that has these.
pub fn split(steps: &mut Vec<Step>, id: &str, parallel: bool) -> Option<Id> {
    change(steps, |all| {
        let (way, i) = find(all, id)?;
        let l = list_mut(all, &way);
        let first = Path { steps: vec![l[i].clone()], ..new_path() };
        l[i] = Step::new(with_paths(parallel, vec![first, new_path()]));
        Some(l[i].id.clone())
    })
}

fn with_paths(parallel: bool, paths: Vec<Path>) -> StepKind {
    if parallel { StepKind::Parallel { paths } } else { StepKind::Alternate { paths } }
}

/// A step with two paths and nothing on them.
pub fn branch(parallel: bool) -> StepKind {
    with_paths(parallel, vec![new_path(), new_path()])
}

/// Whether one or all of the paths of a step are taken. They stay as they are.
pub fn set_parallel(steps: &mut Vec<Step>, id: &str, parallel: bool) -> bool {
    let Some(s) = step_mut(steps, id) else { return false };
    if !s.has_paths() || matches!(s.kind, StepKind::Parallel { .. }) == parallel {
        return false;
    }
    let paths = s.paths_mut().map(std::mem::take).unwrap_or_default();
    s.kind = with_paths(parallel, paths);
    true
}

/// Adds a path after the others of a step.
pub fn add_path(steps: &mut Vec<Step>, id: &str) -> Option<Id> {
    change(steps, |all| {
        let paths = step_mut(all, id)?.paths_mut()?;
        paths.push(new_path());
        paths.last().map(|p| p.id.clone())
    })
}

pub fn rename_path(steps: &mut Vec<Step>, id: &str, name: &str) -> bool {
    path_mut(steps, id).map(|p| p.name = name.into()).is_some()
}

/// Has a path change places with the one before or after it.
pub fn move_path(steps: &mut Vec<Step>, id: &str, up: bool) -> bool {
    let Some((way, i, j)) = find_path(steps, id) else { return false };
    let Some(paths) = list_mut(steps, &way)[i].paths_mut() else { return false };
    let to = if up { j.checked_sub(1) } else { Some(j + 1) };
    match to.filter(|t| *t < paths.len()) {
        Some(t) => {
            paths.swap(j, t);
            true
        }
        None => false,
    }
}

pub fn duplicate_path(m: &Model, steps: &mut Vec<Step>, id: &str) -> Option<Id> {
    let (way, i, j) = find_path(steps, id)?;
    let paths = list_mut(steps, &way)[i].paths_mut()?;
    let new = renewed_path(m, &paths[j]);
    let made = new.id.clone();
    paths.insert(j + 1, new);
    Some(made)
}

/// Takes away a path with what's on it. The others stay, and so does the step, even if it has none left.
pub fn remove_path(steps: &mut Vec<Step>, id: &str) -> Option<Path> {
    let (way, i, j) = find_path(steps, id)?;
    Some(list_mut(steps, &way)[i].paths_mut()?.remove(j))
}

// ------------------------------------------------------- what they're about

/// Why a step can't show what it's about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trouble {
    /// Nothing was chosen yet.
    Unset,
    /// It was deleted from the model.
    Gone,
    /// It's in the model, but not on the diagram.
    NotHere,
    /// The connection is between other objects now.
    Moved,
    /// The flow would lead to itself.
    Itself,
}

/// The objects an edge is drawn between, in the direction of the connection.
pub fn ends(d: &Diagram, edge: &str) -> Option<(Id, Id)> {
    let e = d.edges.get(edge)?;
    Some((d.placements.get(&e.from)?.object.clone(), d.placements.get(&e.to)?.object.clone()))
}

fn joins(d: &Diagram, edge: &str, a: &str, b: &str) -> bool {
    ends(d, edge).is_some_and(|(x, y)| (x == a && y == b) || (x == b && y == a))
}

/// The line that a message goes along. Where things run, a connection has one for each two instances, so it's the one between those
/// that the step has. If there's none it's any line of the connection.
pub fn edge_of(d: &Diagram, connection: &str, from: Option<&Id>, to: Option<&Id>) -> Option<Id> {
    let mut all = d.edges.values().filter(|e| e.connection == connection);
    let first = all.clone().next()?;
    let fits = |e: &&super::EdgeView| from.zip(to).is_some_and(|(a, b)| joins(d, &e.id, a, b));
    Some(all.find(fits).unwrap_or(first).id.clone())
}

fn placement_of(d: &Diagram, object: &str) -> Option<Id> {
    d.placements.values().find(|p| p.object == object).map(|p| p.id.clone())
}

pub fn trouble(m: &Model, f: &Flow, s: &Step) -> Option<Trouble> {
    let d = m.diagrams.get(&f.diagram)?;
    match &s.kind {
        StepKind::Process { object: None } | StepKind::Message { connection: None, .. } | StepKind::Subflow { flow: None } => {
            Some(Trouble::Unset)
        }
        StepKind::Process { object: Some(o) } => match placement_of(d, o) {
            Some(_) => None,
            None if m.objects.contains_key(o) => Some(Trouble::NotHere),
            None => Some(Trouble::Gone),
        },
        StepKind::Message { connection: Some(c), from, to, .. } => {
            if !m.connections.contains_key(c) {
                return Some(Trouble::Gone);
            }
            let Some((a, b)) = edge_of(d, c, from.as_ref(), to.as_ref()).and_then(|e| ends(d, &e)) else { return Some(Trouble::NotHere) };
            let (Some(from), Some(to)) = (from, to) else { return None };
            let fits = (*from == a && *to == b) || (*from == b && *to == a);
            (!fits).then_some(Trouble::Moved)
        }
        StepKind::Subflow { flow: Some(to) } if *to == f.id => Some(Trouble::Itself),
        StepKind::Subflow { flow: Some(to) } => (!m.flows.contains_key(to)).then_some(Trouble::Gone),
        _ => None,
    }
}

/// The steps that have to be mended or completed, in order.
pub fn troubles(m: &Model, f: &Flow) -> Vec<(Id, Trouble)> {
    all(&f.steps).into_iter().filter_map(|s| Some((s.id.clone(), trouble(m, f, s)?))).collect()
}

/// A step that can't show what it's about once something is changed.
#[derive(Clone, Debug, PartialEq)]
pub struct Harm {
    pub flow: Id,
    pub step: Id,
    /// As it's shown, such as 3a.1.
    pub number: String,
    pub trouble: Trouble,
}

/// The steps that were fine before a change, and aren't after it.
pub fn harmed(before: &Model, after: &Model) -> Vec<Harm> {
    let mut out = vec![];
    for f in after.flows.values() {
        let known: BTreeMap<Id, Trouble> = before.flows.get(&f.id).map(|b| troubles(before, b).into_iter().collect()).unwrap_or_default();
        let new: Vec<(Id, Trouble)> = troubles(after, f).into_iter().filter(|(s, t)| *t != Trouble::Unset && !known.contains_key(s)).collect();
        if !new.is_empty() {
            let numbers = numbers(&f.steps);
            out.extend(new.into_iter().map(|(step, trouble)| Harm { flow: f.id.clone(), number: numbers[&step].clone(), step, trouble }));
        }
    }
    out
}

/// What to do with the steps that a change harms.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Mend {
    /// Have them go along with their connection, where that's what happened.
    #[default]
    Follow,
    /// Take them out of their flows.
    Remove,
    /// Leave them. They ask to be mended.
    Leave,
}

/// What has to be done to the flows in the model as it is after a change, for the steps it harms.
pub fn mended(before: &Model, after: &Model, harms: &[Harm], how: Mend) -> Vec<super::Command> {
    let mut by_flow: BTreeMap<&Id, Vec<&Harm>> = BTreeMap::new();
    harms.iter().for_each(|h| by_flow.entry(&h.flow).or_default().push(h));
    let mut out = vec![];
    for (flow, harms) in by_flow {
        let Some(f) = after.flows.get(flow) else { continue };
        let mut steps = f.steps.clone();
        for h in harms {
            match how {
                Mend::Leave => {}
                Mend::Remove => drop(remove(&mut steps, &h.step)),
                Mend::Follow => {
                    let Some(StepKind::Message { connection: Some(c), from, to, .. }) = step_mut(&mut steps, &h.step).map(|s| &mut s.kind) else { continue };
                    let on = after.diagrams.get(&f.diagram).and_then(|d| ends(d, &edge_of(d, c, from.as_ref(), to.as_ref())?));
                    // steps have what's drawn, which can be what the real ends are in
                    let drawn = before.diagrams.get(&f.diagram).and_then(|d| ends(d, &edge_of(d, c, from.as_ref(), to.as_ref())?));
                    let was = drawn.or_else(|| before.connections.get(c).map(|c| (c.from.clone(), c.to.clone())));
                    if let (Some((a, b)), Some(was)) = (on, was) {
                        // it's told in the same direction as before
                        let back = from.as_ref() == Some(&was.1) || to.as_ref() == Some(&was.0);
                        (*from, *to) = if back { (Some(b), Some(a)) } else { (Some(a), Some(b)) };
                    }
                }
            }
        }
        if steps != f.steps {
            let mut fields = serde_json::Map::new();
            fields.insert("steps".into(), serde_json::to_value(&steps).expect("plain data"));
            out.push(super::Command::Patch { kind: super::Kind::Flow, id: flow.clone(), fields });
        }
    }
    out
}

/// A message along an edge. It's told from `from` if that's one of its ends, and else as the connection goes. Against an
/// arrow, it's a response. The connection itself stays as it is.
pub fn message(m: &Model, d: &Diagram, edge: &str, from: Option<&str>) -> Option<StepKind> {
    let (a, b) = ends(d, edge)?;
    let c = m.connections.get(&d.edges.get(edge)?.connection)?;
    let back = a != b && from == Some(&b);
    let response = back && c.direction == Direction::Outgoing;
    let (from, to) = if back { (b, a) } else { (a, b) };
    Some(StepKind::Message { connection: Some(c.id.clone()), from: Some(from), to: Some(to), response })
}

/// Makes an answer of a message, or a message of an answer.
pub fn turn_around(k: &mut StepKind) {
    if let StepKind::Message { from, to, response, .. } = k {
        std::mem::swap(from, to);
        *response = !*response;
    }
}

/// What the next step could be about, going by what's selected.
#[derive(Clone, Debug, PartialEq)]
pub enum Suggestion {
    Nothing,
    One(StepKind),
    /// There are several connections between these two, so it has to be asked which. Each is given with its edge.
    Which(Vec<(Id, StepKind)>),
    /// Two objects without a connection on this diagram.
    Unconnected(StepKind),
}

/// An object gives a process, and a line or two objects a message. `selected` has placements and edges in the order they
/// were selected, which says where the message comes from.
pub fn suggest(m: &Model, d: &Diagram, selected: &[Id]) -> Suggestion {
    let objects: Vec<&Id> = selected.iter().filter_map(|i| d.placements.get(i)).map(|p| &p.object).collect();
    let edges: Vec<&Id> = selected.iter().filter(|i| d.edges.contains_key(*i)).collect();
    if objects.len() + edges.len() != selected.len() {
        return Suggestion::Nothing;
    }
    let from = |e: &str, from: Option<&str>| message(m, d, e, from).map_or(Suggestion::Nothing, Suggestion::One);
    match (&objects[..], &edges[..]) {
        ([o], []) => Suggestion::One(StepKind::Process { object: Some((*o).clone()) }),
        ([], [e]) => from(e, None),
        ([a, b], [e]) if joins(d, e, a, b) => from(e, Some(a)),
        ([a, b], _) => {
            let fit = d.edges.keys().filter(|e| joins(d, e, a, b));
            let mut fit: Vec<(Id, StepKind)> = fit.filter_map(|e| Some((e.clone(), message(m, d, e, Some(a))?))).collect();
            match fit.len() {
                0 => Suggestion::Unconnected(StepKind::Message {
                    connection: None,
                    from: Some((*a).clone()),
                    to: Some((*b).clone()),
                    response: false,
                }),
                1 => Suggestion::One(fit.remove(0).1),
                _ => Suggestion::Which(fit),
            }
        }
        _ => Suggestion::Nothing,
    }
}

/// Which way a step goes along an edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Along {
    Forward,
    Backward,
    Both,
}

/// What a step shows on its diagram, by placement and edge.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Lit {
    pub placements: BTreeSet<Id>,
    pub edges: BTreeMap<Id, Along>,
}

impl Lit {
    pub fn is_empty(&self) -> bool {
        self.placements.is_empty() && self.edges.is_empty()
    }

    fn add(&mut self, other: Lit) {
        self.placements.extend(other.placements);
        for (e, a) in other.edges {
            self.edges.entry(e).and_modify(|now| *now = if *now == a { a } else { Along::Both }).or_insert(a);
        }
    }
}

/// What to point out for a step. The start and the end show all that the flow is about, and steps with paths what each of
/// these starts with.
pub fn lit(m: &Model, f: &Flow, s: &Step) -> Lit {
    let mut out = Lit::default();
    let Some(d) = m.diagrams.get(&f.diagram) else { return out };
    match &s.kind {
        StepKind::Process { object: Some(o) } => out.placements.extend(placement_of(d, o)),
        StepKind::Message { connection: Some(c), from, to, .. } if trouble(m, f, s).is_none() => {
            let e = edge_of(d, c, from.as_ref(), to.as_ref()).expect("no trouble");
            let v = &d.edges[&e];
            out.placements.extend([v.from.clone(), v.to.clone()]);
            let back = ends(d, &e).is_some_and(|(a, b)| a != b && from.as_ref() == Some(&b));
            out.edges.insert(e, if back { Along::Backward } else { Along::Forward });
        }
        // it can still be told who it's between
        StepKind::Message { from, to, .. } => {
            out.placements.extend([from, to].into_iter().flatten().filter_map(|o| placement_of(d, o)));
        }
        StepKind::Introduction | StepKind::Conclusion => {
            all(&f.steps).into_iter().filter(|s| about_something(s)).for_each(|s| out.add(lit(m, f, s)));
        }
        StepKind::Alternate { paths } | StepKind::Parallel { paths } => {
            paths.iter().filter_map(|p| p.steps.first()).filter(|s| s.has_paths() || about_something(s)).for_each(|s| out.add(lit(m, f, s)));
        }
        _ => {}
    }
    out
}

fn about_something(s: &Step) -> bool {
    matches!(s.kind, StepKind::Process { .. } | StepKind::Message { .. })
}

/// The placements and edges that steps are about, each with these steps in order. That's where their numbers are shown.
pub fn on_canvas(m: &Model, f: &Flow) -> Vec<(Id, Vec<Id>)> {
    let Some(d) = m.diagrams.get(&f.diagram) else { return vec![] };
    let mut out: Vec<(Id, Vec<Id>)> = vec![];
    for s in all(&f.steps).into_iter().filter(|s| trouble(m, f, s).is_none()) {
        let at = match &s.kind {
            StepKind::Process { object: Some(o) } => placement_of(d, o),
            StepKind::Message { connection: Some(c), from, to, .. } => edge_of(d, c, from.as_ref(), to.as_ref()),
            _ => None,
        };
        let Some(at) = at else { continue };
        match out.iter_mut().find(|o| o.0 == at) {
            Some(o) => o.1.push(s.id.clone()),
            None => out.push((at, vec![s.id.clone()])),
        }
    }
    out
}

// -------------------------------------------------------------- playing

/// A flow that's being told, and how far it is.
#[derive(Clone, Debug, PartialEq)]
struct Told {
    flow: Id,
    at: Id,
    /// The path that was taken, for steps where one is.
    chosen: BTreeMap<Id, Id>,
    /// The paths of the parallel steps it's in that are done.
    seen: BTreeSet<Id>,
}

/// Why another flow can't be followed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Closed {
    Unset,
    Gone,
    /// It has no steps.
    Empty,
    /// It's being told already, so this would never end.
    Within,
}

/// Goes through a flow step by step, without changing anything. What it's in the middle of is only here.
#[derive(Clone, Debug, PartialEq)]
pub struct Player {
    /// The flows that are being told. Each is waiting at a step for the one after it to end.
    stack: Vec<Told>,
    /// Where it was before each move.
    back: Vec<Vec<Told>>,
}

impl Player {
    /// Nothing for a flow without steps.
    pub fn new(m: &Model, flow: &str) -> Option<Player> {
        Some(Player { stack: vec![start(m, flow)?], back: vec![] })
    }

    fn now(&self) -> &Told {
        self.stack.last().expect("never empty")
    }

    /// The flow that's told now.
    pub fn flow(&self) -> &str {
        &self.now().flow
    }

    /// The step it's at.
    pub fn at(&self) -> &str {
        &self.now().at
    }

    pub fn step<'a>(&self, m: &'a Model) -> Option<&'a Step> {
        step(&m.flows.get(self.flow())?.steps, self.at())
    }

    /// The flow that this one was followed from.
    pub fn from(&self) -> Option<&str> {
        self.stack.len().checked_sub(2).map(|i| self.stack[i].flow.as_str())
    }

    /// Whether what it's at is still there.
    pub fn is_valid(&self, m: &Model) -> bool {
        self.stack.iter().all(|t| m.flows.get(&t.flow).is_some_and(|f| step(&f.steps, &t.at).is_some()))
    }

    /// Whether a path was already gone through.
    pub fn has_seen(&self, path: &str) -> bool {
        self.now().seen.contains(path)
    }

    /// The path that was taken at a step.
    pub fn chosen(&self, step: &str) -> Option<&str> {
        self.now().chosen.get(step).map(String::as_str)
    }

    fn go(&mut self, to: Option<Vec<Told>>) -> bool {
        let Some(to) = to else { return false };
        self.back.push(std::mem::replace(&mut self.stack, to));
        true
    }

    /// Goes on by one. Steps with a choice lead onto the path that was taken last, or the first. Parallel paths come one
    /// after the other. Another flow is passed by, unless it's followed. At the end of that, it's back in this one.
    pub fn next(&mut self, m: &Model) -> bool {
        let to = self.onward(m);
        self.go(to)
    }

    pub fn has_next(&self, m: &Model) -> bool {
        self.onward(m).is_some()
    }

    /// Back to where it was before the last move.
    pub fn previous(&mut self) -> bool {
        match self.back.pop() {
            Some(b) => {
                self.stack = b;
                true
            }
            None => false,
        }
    }

    pub fn has_previous(&self) -> bool {
        !self.back.is_empty()
    }

    fn onward(&self, m: &Model) -> Option<Vec<Told>> {
        let mut new = self.stack.clone();
        let t = new.last_mut()?;
        let done = advance(&m.flows.get(&t.flow)?.steps, t);
        if done { Some(new) } else { self.returned(m) }
    }

    /// In the flow before this one, after the step it was followed from. If that's the last, it's at that again.
    fn returned(&self, m: &Model) -> Option<Vec<Told>> {
        let mut new = self.stack.clone();
        new.pop();
        let t = new.last_mut()?;
        leave(&m.flows.get(&t.flow)?.steps, t);
        Some(new)
    }

    /// Takes a path of the step it's at, or of one it's on a path of.
    pub fn take(&mut self, m: &Model, path: &str) -> bool {
        let to = self.onto(m, path);
        self.go(to)
    }

    fn onto(&self, m: &Model, id: &str) -> Option<Vec<Told>> {
        let mut new = self.stack.clone();
        let t = new.last_mut()?;
        let steps = &m.flows.get(&t.flow)?.steps;
        let (way, i, j) = find_path(steps, id)?;
        let s = &list(steps, &way)[i];
        let p = &s.paths()[j];
        if s.id != t.at {
            let (_, on) = around(steps, &t.at).into_iter().find(|a| a.0.id == s.id)?;
            t.seen.insert(on.id.clone());
        }
        t.chosen.insert(s.id.clone(), p.id.clone());
        match p.steps.first() {
            Some(first) => land(t, first),
            None => {
                t.seen.insert(p.id.clone());
                t.at = s.id.clone();
                if matches!(s.kind, StepKind::Alternate { .. }) && !leave(steps, t) {
                    return self.returned(m);
                }
            }
        }
        Some(new)
    }

    /// The parallel step it's at, or on a path of.
    pub fn parallel<'a>(&self, m: &'a Model) -> Option<&'a Step> {
        let steps = &m.flows.get(self.flow())?.steps;
        let is = |s: &&Step| matches!(s.kind, StepKind::Parallel { .. });
        self.step(m).filter(is).or_else(|| around(steps, self.at()).into_iter().map(|a| a.0).rfind(is))
    }

    /// Leaves the parallel paths, whether or not all were seen, and goes on with what comes after them.
    pub fn rejoin(&mut self, m: &Model) -> bool {
        let to = (|| {
            let at = self.parallel(m)?.id.clone();
            let mut new = self.stack.clone();
            let t = new.last_mut()?;
            t.at = at;
            if leave(&m.flows.get(&t.flow)?.steps, t) { Some(new) } else { self.returned(m) }
        })();
        self.go(to)
    }

    /// The flow that the step it's at leads to.
    pub fn leads_to<'a>(&self, m: &'a Model) -> Result<&'a Flow, Closed> {
        let Some(StepKind::Subflow { flow: Some(to) }) = self.step(m).map(|s| &s.kind) else { return Err(Closed::Unset) };
        if self.stack.iter().any(|t| t.flow == *to) {
            return Err(Closed::Within);
        }
        let f = m.flows.get(to).ok_or(Closed::Gone)?;
        if f.steps.is_empty() { Err(Closed::Empty) } else { Ok(f) }
    }

    /// Goes into the other flow that this step is about.
    pub fn follow(&mut self, m: &Model) -> bool {
        let to = self.leads_to(m).ok().and_then(|f| {
            let mut new = self.stack.clone();
            new.push(start(m, &f.id)?);
            Some(new)
        });
        self.go(to)
    }

    /// Leaves a flow that was followed before its end.
    pub fn come_back(&mut self, m: &Model) -> bool {
        let to = self.returned(m);
        self.go(to)
    }

    /// Goes to any step of the flow. Going back from there leads through the steps before it, as if they had been told.
    pub fn jump(&mut self, m: &Model, id: &str) -> bool {
        let Some(f) = m.flows.get(self.flow()) else { return false };
        if step(&f.steps, id).is_none() {
            return false;
        }
        let Some(mut t) = start(m, &f.id) else { return false };
        t.chosen = self.now().chosen.clone();
        t.chosen.extend(around(&f.steps, id).into_iter().map(|(s, p)| (s.id.clone(), p.id.clone())));
        let outer = self.stack[..self.stack.len() - 1].to_vec();
        let with = |t: &Told| outer.iter().cloned().chain([t.clone()]).collect::<Vec<_>>();
        // what was told before this flow was entered stays
        let entered = self.back.iter().rposition(|b| b.len() < self.stack.len()).map_or(0, |i| i + 1);
        self.back.truncate(entered);
        // each step is passed once at most
        for _ in 0..all(&f.steps).len() {
            if t.at == id {
                break;
            }
            self.back.push(with(&t));
            if !advance(&f.steps, &mut t) {
                break;
            }
        }
        t.at = id.into();
        self.stack = with(&t);
        true
    }
}

fn start(m: &Model, flow: &str) -> Option<Told> {
    let f = m.flows.get(flow)?;
    Some(Told { flow: f.id.clone(), at: f.steps.first()?.id.clone(), chosen: BTreeMap::new(), seen: BTreeSet::new() })
}

fn land(t: &mut Told, s: &Step) {
    if matches!(s.kind, StepKind::Parallel { .. }) {
        s.paths().iter().for_each(|p| {
            t.seen.remove(&p.id);
        });
    }
    t.at = s.id.clone();
}

/// Goes on by one in the same flow. False at its end.
fn advance(steps: &[Step], t: &mut Told) -> bool {
    let Some(s) = step(steps, &t.at) else { return false };
    let onto = match &s.kind {
        StepKind::Alternate { paths } => {
            let p = paths.iter().find(|p| t.chosen.get(&s.id) == Some(&p.id)).or(paths.first());
            t.chosen.extend(p.map(|p| (s.id.clone(), p.id.clone())));
            p
        }
        StepKind::Parallel { paths } => unseen(paths, t),
        _ => None,
    };
    match onto.and_then(|p| p.steps.first()) {
        Some(first) => {
            land(t, first);
            true
        }
        None => leave(steps, t),
    }
}

fn unseen<'a>(paths: &'a [Path], t: &Told) -> Option<&'a Path> {
    paths.iter().find(|p| !p.steps.is_empty() && !t.seen.contains(&p.id))
}

/// Goes to what comes after a step with all that's on its paths. At the end of a path, that's the next parallel one, or
/// what comes after the step with the paths. False at the end of the flow, and then it stays where it is.
fn leave(steps: &[Step], t: &mut Told) -> bool {
    let mut at = t.at.clone();
    while let Some((way, i)) = find(steps, &at) {
        if let Some(next) = list(steps, &way).get(i + 1) {
            land(t, next);
            return true;
        }
        let Some((s, p)) = around(steps, &at).pop() else { return false };
        if let StepKind::Parallel { paths } = &s.kind {
            t.seen.insert(p.id.clone());
            if let Some(first) = unseen(paths, t).and_then(|p| p.steps.first()) {
                land(t, first);
                return true;
            }
        }
        at = s.id.clone();
    }
    false
}
