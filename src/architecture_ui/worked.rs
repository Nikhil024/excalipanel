//! Who worked on diagrams and flows, and how often they were opened and changed in a time.

use super::App;
use super::overview::{ranges, today};
use super::inspector::pick;
use crate::architecture::{Id, Kind, Project, plain_name};
use crate::lang::{fill, t};
use egui::Ui;
use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

/// Everybody who changed something, by what it was.
type People = HashMap<Id, BTreeSet<String>>;

#[derive(Default)]
pub struct Worked {
    /// For which project that was, and how long its history was then.
    made: Option<(Id, usize, Arc<People>)>,
}

/// How often something was opened, and how often it was changed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Often {
    pub opened: u32,
    pub changed: u32,
}

/// What the history of a project says of who changed its diagrams and flows. Some may have had no name.
fn people(p: &Project) -> People {
    let mut out = People::new();
    let about = [Kind::Diagram, Kind::Flow].map(|k| serde_json::to_value(k).ok().and_then(|v| v.as_str().map(String::from)).unwrap_or_default());
    for e in &p.journal {
        for s in e.subject.iter().chain(e.changes.iter().map(|c| &c.subject)).filter(|s| about.contains(&s.kind)) {
            if !out.get(&s.id).is_some_and(|l| l.contains(&e.author)) {
                out.entry(s.id.clone()).or_default().insert(e.author.clone());
            }
        }
    }
    out
}

impl App {
    /// Who worked on what. It's only worked out again once the history has more in it.
    pub(super) fn people_at(&mut self) -> Arc<People> {
        let Some(p) = self.session().map(|s| s.project()) else { return Default::default() };
        let (id, n) = (p.id.clone(), p.journal.len());
        if let Some((_, _, l)) = self.architecture.worked.made.as_ref().filter(|m| m.0 == id && m.1 == n) {
            return l.clone();
        }
        let l = Arc::new(people(p));
        self.architecture.worked.made = Some((id, n, l.clone()));
        l
    }

    /// How often each of these was opened and changed in the time that's chosen.
    pub(super) fn how_often(&mut self, ids: &[Id]) -> HashMap<Id, Often> {
        let (u, range, now) = (self.usage(), self.architecture.local.range, today());
        if let Some(all) = self.everybody_in(range) {
            return ids.iter().map(|id| (id.clone(), all.get(id).map(|u| u.often).unwrap_or_default())).collect();
        }
        ids.iter().map(|id| (id.clone(), Often { opened: u.opened.count(id, range, now), changed: u.changed.count(id, range, now) })).collect()
    }

    /// The time that's counted. It's the same one on all pages.
    pub(super) fn range_pick(&mut self, ui: &mut Ui, salt: &str) {
        ui.scope(|ui| {
            ui.set_max_width(170.0);
            if let Some(r) = pick(ui, salt, t("arch.counted_in", "Time that's counted"), &self.architecture.local.range.clone(), &ranges()) {
                self.architecture.local.range = r;
            }
        });
    }
}

/// The people at something in a line, in the order of their names.
pub(super) fn names_of(l: Option<&BTreeSet<String>>) -> String {
    let mut all: Vec<&str> = l.into_iter().flatten().map(String::as_str).filter(|n| !n.trim().is_empty()).collect();
    all.sort_by_cached_key(|n| plain_name(n));
    match all.len() {
        0 => String::new(),
        1..=3 => all.join(", "),
        n => fill("arch.and_more_people", "{names} and {n} more", &[("names", &all[..2].join(", ")), ("n", &(n - 2).to_string())]),
    }
}
