//! What's undone on a board: only what one did oneself. So a step is what changed in it, and not how all of the drawing was before. Taking it back
//! leaves what others did to the same elements since.

use super::join::{joined, same};
use super::order;
use crate::editor::{Ids, Snapshot};
use crate::model::Element;
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

const MOST: usize = 500;

type Part = (Option<Arc<Element>>, Option<Arc<Element>>);

/// What one change did: each element before it and after it, and the paper.
#[derive(Clone, Debug, Default)]
pub struct Step {
    parts: BTreeMap<String, Part>,
    paper: Option<(String, String)>,
    selected: (Ids, Ids),
}

#[derive(Clone, Debug, Default)]
pub struct Steps {
    pub undo: Vec<Step>,
    pub redo: Vec<Step>,
    /// Goes up with each change, by whomever, so that nobody has to look through all of them to find out.
    pub changes: u64,
}

fn by_id(all: &[Arc<Element>]) -> HashMap<&str, &Arc<Element>> {
    all.iter().map(|e| (e.id.as_str(), e)).collect()
}

/// What's different between two states, by the ids of what is.
pub fn between(before: &[Arc<Element>], now: &[Arc<Element>]) -> BTreeMap<String, Part> {
    let was = by_id(before);
    let mut out = BTreeMap::new();
    let mut left = was.len();
    for e in now {
        match was.get(e.id.as_str()) {
            Some(b) => {
                left -= 1;
                if !Arc::ptr_eq(b, e) && !same(b, e) {
                    out.insert(e.id.clone(), (Some((*b).clone()), Some(e.clone())));
                }
            }
            None => drop(out.insert(e.id.clone(), (None, Some(e.clone())))),
        }
    }
    if left > 0 {
        let is = by_id(now);
        for e in before.iter().filter(|e| !is.contains_key(e.id.as_str())) {
            out.insert(e.id.clone(), (Some(e.clone()), None));
        }
    }
    out
}

/// Puts other elements in place of those with the same ids, or takes them out. All of them stay in their order.
pub fn put(all: &mut Snapshot, mut new: BTreeMap<String, Option<Arc<Element>>>) {
    all.retain_mut(|e| match new.remove(&e.id) {
        Some(Some(n)) => {
            *e = n;
            true
        }
        Some(None) => false,
        None => true,
    });
    all.extend(new.into_values().flatten());
    order::sort(all);
}

impl Steps {
    /// Notes what one did. Nothing if it's as it was.
    pub fn add(&mut self, before: (&[Arc<Element>], &Ids, &str), now: (&[Arc<Element>], &Ids, &str)) {
        let s = Step { parts: between(before.0, now.0), paper: (before.2 != now.2).then(|| (before.2.into(), now.2.into())), selected: (before.1.clone(), now.1.clone()) };
        if s.parts.is_empty() && s.paper.is_none() {
            return;
        }
        self.changes += 1;
        self.undo.push(s);
        self.redo.clear();
        if self.undo.len() > MOST {
            self.undo.remove(0);
        }
    }

    /// Takes the last step back, or does it again. Gives the elements, the paper and what's selected after it.
    pub fn step(&mut self, back: bool, now: &[Arc<Element>], paper: &str) -> Option<(Snapshot, String, Ids)> {
        let s = if back { self.undo.pop() } else { self.redo.pop() }?;
        let here = by_id(now);
        let mut new = BTreeMap::new();
        for (id, (before, after)) in &s.parts {
            let (from, to) = if back { (after, before) } else { (before, after) };
            let is = here.get(id.as_str()).copied();
            // what somebody else took away meanwhile stays away, unless it's this that took it away before
            let gone = is.is_none() && from.is_some();
            let mut e = if gone { None } else { joined(from.as_ref(), to.as_ref(), is) };
            if let Some(x) = e.as_mut().filter(|x| is.is_none_or(|i| !Arc::ptr_eq(i, x))) {
                // it counts as a change of its own, as others may have seen later ones
                let most = [from.as_ref(), to.as_ref(), is].into_iter().flatten().map(|e| e.version).max().unwrap_or(0);
                let x = Arc::make_mut(x);
                x.version = x.version.max(most);
                x.touch();
            }
            new.insert(id.clone(), e);
        }
        let mut all = now.to_vec();
        put(&mut all, new);
        let paper = match &s.paper {
            Some((a, b)) if paper == if back { b } else { a } => if back { a.clone() } else { b.clone() },
            _ => paper.to_string(),
        };
        let selected = if back { s.selected.0.clone() } else { s.selected.1.clone() };
        if back { self.redo.push(s) } else { self.undo.push(s) }
        self.changes += 1;
        Some((all, paper, selected))
    }
}
