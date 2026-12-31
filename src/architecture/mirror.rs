//! Somebody's copy of a landscape on a server. What they do is seen at once and waits in a queue until the server has it; what
//! others do goes below that. If the two can't be joined, one's own change is put aside, and never lost without a word.
//!
//! There's no network in here. Whoever has one takes [`Mirror::to_send`], and gives back what comes of it.

use super::shared::{self, Deed, Delta, Overlap, Refusal, Request, joined, taking_back};
use super::{Change, ChangeSet, Command, Error, Id, Model, Project, Session, Showing, history};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// More of what's been put aside than this nobody looks through.
const MOST_ASIDE: usize = 20;

#[derive(Debug)]
pub struct Mirror {
    /// As the server has it, after the change `seq`.
    base: Project,
    pub seq: u64,
    queue: Vec<Waiting>,
    /// The one that was sent and has no answer yet. It's sent again just as it was, so that it's never done twice.
    sent: Option<Request>,
    pub aside: Vec<Aside>,
    /// Whether whoever has this copy may change it.
    pub can_change: bool,
    /// Whether how things are now is only changed by proposals, so that nobody finds that out from the server.
    pub closed: bool,
    /// The teams they're in, for what's locked. Nothing if they're an admin, whom no lock is for.
    pub teams: Option<BTreeSet<Id>>,
}

#[derive(Clone, Debug)]
struct Waiting {
    id: Id,
    deed: Deed,
    /// What it was done to.
    before: Model,
}

/// Something that couldn't be done, with what it was, to be looked at and kept.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Aside {
    pub label: String,
    /// In plain English.
    pub why: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub both: Vec<Overlap>,
    pub time: i64,
    /// The landscape as it was with that.
    pub mine: Model,
}

/// What's kept on the computer, for when the app starts again.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Kept {
    pub seq: u64,
    pub base: Project,
    pub queue: Vec<(Id, Deed)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sent: Option<Request>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub aside: Vec<Aside>,
}

/// What a deed is called in lists.
pub fn label_of(d: &Deed) -> String {
    match d {
        Deed::Change { label, .. } => label.clone(),
        Deed::KeepVersion { name, .. } => format!("Keep the version {name}"),
        Deed::DescribeVersion { name, .. } => format!("Describe the version {name}"),
        Deed::DeleteVersion { .. } => "Delete a version".into(),
        Deed::Revert { .. } => "Go back to a version".into(),
        Deed::NewDraft { name, .. } => format!("Start the proposal {name}"),
        Deed::NewPrivateDraft { name, .. } => format!("Start the proposal {name}"),
        Deed::ShowDraft { .. } => "Show a proposal to others".into(),
        Deed::DescribeDraft { name, .. } => format!("Describe the proposal {name}"),
        Deed::ArchiveDraft { archived: true, .. } => "Archive a proposal".into(),
        Deed::ArchiveDraft { .. } => "Take up a proposal again".into(),
        Deed::DeleteDraft { .. } => "Delete a proposal".into(),
        Deed::Merge { .. } => "Merge a proposal".into(),
        Deed::Plan { .. } => "Change when versions are kept".into(),
    }
}

fn draft_of(d: &Deed) -> Option<&Id> {
    if let Deed::Change { draft, .. } = d { draft.as_ref() } else { None }
}

fn space(p: &Project, draft: Option<&Id>) -> Option<Model> {
    match draft {
        None => Some(p.model.clone()),
        Some(d) => p.drafts.iter().find(|x| x.id == *d).map(|x| x.model.clone()),
    }
}

impl Mirror {
    /// How many changes the server doesn't have yet.
    pub fn waiting(&self) -> usize {
        self.queue.len()
    }

    /// What to send next. One after the other, as each is made on top of the one before.
    pub fn to_send(&mut self) -> Option<Request> {
        if self.sent.is_none() {
            let w = self.queue.first()?;
            self.sent = Some(Request { id: w.id.clone(), base: self.seq, deed: w.deed.clone() });
        }
        self.sent.clone()
    }

    /// What the server has, for finding out which images there are.
    pub fn base(&self) -> &Project {
        &self.base
    }

    pub fn kept(&self) -> Kept {
        Kept { seq: self.seq, base: self.base.clone(), queue: self.queue.iter().map(|w| (w.id.clone(), w.deed.clone())).collect(), sent: self.sent.clone(), aside: self.aside.clone() }
    }
}

/// A model that was changed by a deed, whether it still fits anywhere or not.
fn with_deed(w: &Waiting) -> Model {
    match &w.deed {
        Deed::Change { commands, .. } => super::tried(&w.before, commands, 0).unwrap_or_else(|_| w.before.clone()),
        _ => w.before.clone(),
    }
}

impl Session {
    /// A copy of a landscape on a server.
    pub fn mirrored(p: Project, seq: u64) -> Session {
        let mut s = Session::new(p.clone());
        s.mirror = Some(Box::new(Mirror { base: p, seq, queue: vec![], sent: None, aside: vec![], can_change: false, closed: false, teams: None }));
        s
    }

    /// The same as it was when the app was closed, with what still waits.
    pub fn mirrored_again(k: Kept) -> Session {
        let mut s = Session::mirrored(k.base, k.seq);
        let m = s.mirror.as_mut().expect("just made");
        m.sent = k.sent;
        m.aside = k.aside;
        m.queue = k.queue.into_iter().map(|(id, deed)| Waiting { id, deed, before: Model::default() }).collect();
        s.make_again(false);
        s
    }

    pub fn mirror(&self) -> Option<&Mirror> {
        self.mirror.as_deref()
    }

    pub fn mirror_mut(&mut self) -> Option<&mut Mirror> {
        self.mirror.as_deref_mut()
    }

    /// Notes something that was done here, to be sent.
    pub(super) fn queue_up(&mut self, id: Id, deed: Deed, before: Model) {
        if let Some(m) = &mut self.mirror {
            m.queue.push(Waiting { id, deed, before });
        }
    }

    /// The server tells of a change. Says no if it isn't the next one, and then it's to be loaded again from where it was.
    pub fn take_delta(&mut self, d: &Delta) -> Result<(), Error> {
        let Some(m) = &mut self.mirror else { return Ok(()) };
        if d.seq <= m.seq {
            // it was told already
            return Ok(());
        }
        if d.seq != m.seq + 1 {
            return Err(shared::apart(""));
        }
        let mut p = m.base.clone();
        d.apply(&mut p)?;
        (m.base, m.seq) = (p, d.seq);
        let own = !d.request.is_empty() && m.queue.first().is_some_and(|w| w.id == d.request);
        if own {
            m.queue.remove(0);
            m.sent = None;
        }
        self.make_again(!own);
        Ok(())
    }

    /// The server did nothing, as it's like that already.
    pub fn was_done(&mut self, request: &str) {
        let Some(m) = &mut self.mirror else { return };
        if m.queue.first().is_some_and(|w| w.id == request) {
            m.queue.remove(0);
            m.sent = None;
            self.make_again(false);
        }
    }

    /// The server doesn't do it. It's put aside, and what was done after it is looked at anew.
    pub fn was_refused(&mut self, request: &str, why: &str, both: Vec<Overlap>, time: i64) {
        let Some(m) = &mut self.mirror else { return };
        if m.queue.first().is_some_and(|w| w.id == request) {
            let w = m.queue.remove(0);
            m.sent = None;
            put_aside(m, &w, why, both, time);
            self.make_again(true);
        }
    }

    /// Nothing may be changed any more, so what still waits is put aside, and never sent.
    pub fn refuse_all(&mut self, why: &str, time: i64) {
        let Some(m) = &mut self.mirror else { return };
        if m.queue.is_empty() {
            return;
        }
        m.sent = None;
        for w in std::mem::take(&mut m.queue) {
            put_aside(m, &w, why, vec![], time);
        }
        self.make_again(true);
    }

    /// The server can't tell any more what was there when it was asked for. It's asked for anew, from what's known now.
    pub fn ask_anew(&mut self) {
        let Some(m) = &mut self.mirror else { return };
        if m.sent.take().is_some()
            && let Some(w) = m.queue.first_mut()
        {
            w.id = crate::model::new_id();
        }
    }

    /// All of it was loaded again, as too much was missed.
    pub fn take_whole(&mut self, p: Project, seq: u64) {
        let Some(m) = &mut self.mirror else { return };
        // what was sent may have been done, which can't be known from the outcome. The same id is answered the same
        (m.base, m.seq) = (p, seq);
        self.make_again(true);
    }

    /// Puts together what's shown: what the server has, and what's still waiting on top of it.
    fn make_again(&mut self, others: bool) {
        let Some(mut m) = self.mirror.take() else { return };
        let mut s = Session::new(m.base.clone());
        let time = crate::model::now_ms();
        let mut left: Vec<Waiting> = vec![];
        for (i, mut w) in std::mem::take(&mut m.queue).into_iter().enumerate() {
            let draft = draft_of(&w.deed).cloned();
            let Some(now) = space(s.project(), draft.as_ref()) else {
                put_aside(&mut m, &w, "The proposal isn't there any more.", vec![], time);
                m.sent = m.sent.take().filter(|_| i > 0);
                continue;
            };
            let moved = others && !w.before.landscape.id.is_empty() && !is_same(&w.before, &now);
            let mut done = Ok(());
            if let Deed::Change { commands, .. } = &mut w.deed
                && moved
            {
                let d = draft.as_ref().and_then(|d| s.project().drafts.iter().find(|x| x.id == *d).cloned());
                done = joined(&w.before, d.as_ref(), &now, commands, "", time).map(|new| {
                    // the same commands would write over what others did to the same list, such as what's drawn
                    let set = history::diff(&now, &new);
                    let fresh = taking_back(&now, &set, true);
                    *commands = fresh;
                });
            }
            let nothing = matches!(&w.deed, Deed::Change { commands, .. } if commands.is_empty());
            if done.is_ok() && !nothing {
                done = shared::carry_out(&mut s, &w.deed, "", time).map_err(Refusal::Wrong);
            }
            match done {
                Ok(()) if nothing && m.sent.as_ref().is_none_or(|r| r.id != w.id) => {}
                Ok(()) => {
                    w.before = now;
                    left.push(w);
                }
                // it's on its way, so the server is the one that says what comes of it
                Err(_) if m.sent.as_ref().is_some_and(|r| r.id == w.id) => {
                    w.before = now;
                    left.push(w);
                }
                Err(Refusal::Wrong(e)) => put_aside(&mut m, &w, &e.message, vec![], time),
                Err(Refusal::Both(l)) => put_aside(&mut m, &w, "Somebody else changed the same.", l, time),
            }
        }
        m.queue = left;
        self.mirror = Some(m);
        self.become_project(s.project().clone());
    }

    /// Whether the last step was taken back or done again here, for a copy where that's a change like any other.
    pub(super) fn step_mirrored(&mut self, set: &ChangeSet, label: &str, back: bool) -> Result<bool, Error> {
        let commands = taking_back(self.model(), set, !back);
        if commands.is_empty() {
            return Ok(false);
        }
        let label = if back { format!("Undo: {label}") } else { format!("Redo: {label}") };
        self.change_mirrored(&label, commands)?;
        Ok(true)
    }

    /// Does something that isn't a step of its own.
    fn change_mirrored(&mut self, label: &str, commands: Vec<Command>) -> Result<(), Error> {
        let showing = self.showing().clone();
        let steps = self.steps_apart();
        let t = super::Transaction { revision: self.revision(), author: self.author.clone(), time: crate::model::now_ms(), label: label.into(), commands };
        let done = self.carry_out(&t, None).map(drop);
        self.steps_again(steps);
        debug_assert!(showing == *self.showing());
        done
    }

    /// Whether an object is locked for whoever has this copy.
    pub fn is_locked_here(&self, object: &str) -> bool {
        let Some(teams) = self.mirror.as_ref().and_then(|m| m.teams.as_ref()) else { return false };
        // in a proposal anybody can try something
        *self.showing() == Showing::Current && self.model().objects.get(object).is_some_and(|o| o.locked && !o.teams.is_empty() && !o.teams.iter().any(|t| teams.contains(t)))
    }
}

fn is_same(a: &Model, b: &Model) -> bool {
    a.changed_in(b).iter().all(|c: &Change| matches!((&c.before, &c.after), (Some(x), Some(y)) if shared::fields_only_quiet(x, y)))
}

fn put_aside(m: &mut Mirror, w: &Waiting, why: &str, both: Vec<Overlap>, time: i64) {
    m.aside.push(Aside { label: label_of(&w.deed), why: why.into(), both, time, mine: with_deed(w) });
    let more = m.aside.len().saturating_sub(MOST_ASIDE);
    m.aside.drain(..more);
}
