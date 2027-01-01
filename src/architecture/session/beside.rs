//! What a file has beside its model besides releases: what was found running, and dashboards. Each change is one step that can be taken back, and none
//! changes the model. A server keeps these itself, so a copy of a shared landscape has none in here.

use super::super::dashboards::{Dashboard, MOST_BOARDS, tidied};
use super::super::runs::{self, Look, MOST_LOOKS};
use super::{Aside, ChangeSet, Code, Error, Id, Project, Session, Showing, read_only};
use crate::model::now_ms;

/// As they were before a step and after it.
#[derive(Clone, Debug, Default)]
pub(super) struct Steps {
    looks: Vec<(Option<Look>, Option<Look>)>,
    dashboards: Vec<(Option<Dashboard>, Option<Dashboard>)>,
}

fn put<T: Clone>(all: &mut Vec<T>, id: impl Fn(&T) -> &Id, steps: &[(Option<T>, Option<T>)], back: bool) {
    for (a, b) in steps {
        let (from, to) = if back { (b, a) } else { (a, b) };
        let Some(i) = from.as_ref().or(to.as_ref()).map(|x| id(x).clone()) else { continue };
        match (all.iter().position(|x| *id(x) == i), to) {
            (Some(n), Some(x)) => all[n] = x.clone(),
            (Some(n), None) => drop(all.remove(n)),
            (None, Some(x)) => all.push(x.clone()),
            (None, None) => {}
        }
    }
}

impl Steps {
    pub(super) fn is_empty(&self) -> bool {
        self.looks.is_empty() && self.dashboards.is_empty()
    }

    pub(super) fn put(&self, p: &mut Project, back: bool) {
        put(&mut p.looks, |l| &l.id, &self.looks, back);
        put(&mut p.dashboards, |d| &d.id, &self.dashboards, back);
    }
}

fn no(field: &str, message: String) -> Error {
    Error { code: Code::InvalidField, message, id: Id::new(), field: field.into() }
}

impl Session {
    fn may_beside(&self) -> Result<(), Error> {
        if self.mirror.is_some() || self.showing != Showing::Current {
            return Err(read_only("That's only changed next to how things are now."));
        }
        Ok(())
    }

    fn beside(&mut self, label: &str, others: Steps) {
        others.put(&mut self.project, false);
        self.stepped_to(ChangeSet { revision: self.revision(), changes: vec![] }, label, None, Aside { others, ..Default::default() });
    }

    /// Keeps what was found, in place of what was found there before. What was found in environments that are gone goes with it.
    pub fn keep_look(&mut self, label: &str, l: Look) -> Result<(), Error> {
        self.may_beside()?;
        let l = runs::tidied(l, now_ms()).map_err(|e| no("looks", e))?;
        let all = &self.project.looks;
        let gone = runs::gone(&self.project.model, all);
        let same = |x: &&Look| x.environment == l.environment && x.cluster == l.cluster;
        let mut looks: Vec<(Option<Look>, Option<Look>)> = all.iter().filter(|x| gone.contains(&x.id) || same(x)).map(|x| (Some(x.clone()), None)).collect();
        if all.len() - looks.len() >= MOST_LOOKS {
            return Err(no("looks", format!("There can be {MOST_LOOKS} clusters at most.")));
        }
        looks.push((None, Some(l)));
        self.beside(label, Steps { looks, ..Default::default() });
        Ok(())
    }

    /// Forgets what was found in a cluster.
    pub fn forget_look(&mut self, label: &str, id: &str) -> Result<(), Error> {
        self.may_beside()?;
        let Some(l) = self.project.looks.iter().find(|l| l.id == id).cloned() else { return Ok(()) };
        self.beside(label, Steps { looks: vec![(Some(l), None)], ..Default::default() });
        Ok(())
    }

    /// Adds a dashboard, or changes the one with this id.
    pub fn put_dashboard(&mut self, label: &str, d: Dashboard) -> Result<(), Error> {
        self.may_beside()?;
        let was = self.project.dashboards.iter().find(|x| x.id == d.id).cloned();
        if was.is_none() && self.project.dashboards.len() >= MOST_BOARDS {
            return Err(no("dashboards", format!("There can be {MOST_BOARDS} dashboards at most.")));
        }
        let mut d = tidied(d).map_err(|e| no("dashboards", e))?;
        d.updated = now_ms();
        d.created = was.as_ref().map_or(d.updated, |w| w.created);
        if was.as_ref().is_some_and(|w| Dashboard { updated: w.updated, ..d.clone() } == *w) {
            return Ok(());
        }
        self.beside(label, Steps { dashboards: vec![(was, Some(d))], ..Default::default() });
        Ok(())
    }

    pub fn delete_dashboard(&mut self, label: &str, id: &str) -> Result<(), Error> {
        self.may_beside()?;
        let Some(d) = self.project.dashboards.iter().find(|d| d.id == id).cloned() else { return Ok(()) };
        self.beside(label, Steps { dashboards: vec![(Some(d), None)], ..Default::default() });
        Ok(())
    }
}
