//! A project while it's open: one model for all tabs that show it, with its history and its file.

mod beside;

use super::files_of;
use super::shared::Deed;
use super::{
    Camera, ChangeSet, Code, Command, Domain, Draft, DraftStatus, Error, Graph, Id, JournalEntry, Kind, Landscape, Model, Object, ObjectKind, Project,
    ReadError, Record, Status, Subject, Transaction, Version, refit, refit_after, run, swap, tried,
};
use super::delivery::{MOST_IN_FILE, Release};
use super::memory::{self, Heard, Meant, Memory};
use super::{history, merge, review, schedule};
use crate::model::{Files, new_id, now_ms};
use serde_json::json;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// As in a drawing.
const STEPS: usize = 500;

/// What's in front of a project: how it is now, how it once was, or a proposal. All of its tabs show the same.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Default)]
pub enum Showing {
    #[default]
    Current,
    /// By the id of the version.
    Version(Id),
    Draft(Id),
    /// What a draft started from, to compare it.
    Base(Id),
}

/// What a step did besides changing the model.
#[derive(Clone, Debug, Default)]
struct Aside {
    /// A draft that was merged by it, and its revision then.
    merged: Option<(Id, u64)>,
    /// Versions that were kept along with it.
    versions: Vec<Version>,
    /// Releases as they were before it and after it. They're no part of the model.
    releases: Vec<(Option<Release>, Option<Release>)>,
    /// The same for memories.
    memories: Vec<(Option<Memory>, Option<Memory>)>,
    /// The same for looks at what runs and for dashboards.
    others: beside::Steps,
}

/// One thing the user did, whatever tab it was in.
#[derive(Clone, Debug)]
struct Done {
    label: String,
    set: ChangeSet,
    /// Tells the states before and after it apart from all others.
    before: u64,
    after: u64,
    /// The diagram it was done on, to show it again when it's taken back.
    diagram: Option<Id>,
    aside: Aside,
}

#[derive(Debug, Default)]
pub(super) struct Steps {
    undo: Vec<Done>,
    redo: Vec<Done>,
}

#[derive(Debug)]
pub struct Session {
    project: Project,
    /// That of what's shown.
    graph: Arc<Graph>,
    pub path: Option<PathBuf>,
    /// What `graph` was when all frames were seen to fit. Else they've to be looked at first.
    fitted: Option<Arc<Graph>>,
    /// What was done to the current model, and to each draft.
    steps: HashMap<Showing, Steps>,
    showing: Showing,
    /// Goes up when something else is shown, so that all that was made from the model is made again.
    look: u64,
    /// The state all of it is in now. Taking a step back leads to the one before again.
    state: u64,
    last_state: u64,
    /// The state that's in the file.
    saved: Option<u64>,
    /// Who changes it now, for the history. Empty if that's not known.
    pub author: String,
    /// Their id on the server that this is a copy from. In a file nobody has one.
    pub user: Id,
    number: u64,
    /// Why the last step couldn't be taken back.
    pub last_problem: Option<String>,
    /// If it's a copy of what a server has.
    pub(super) mirror: Option<Box<super::mirror::Mirror>>,
    /// The id that the next version or draft is to have.
    pub(super) given: Option<Id>,
}

/// Why a file couldn't be opened as a project.
#[derive(Debug)]
pub enum OpenError {
    Read(ReadError),
    /// The records don't fit together. It has the first thing that's wrong, and how many there are.
    Broken(Error, usize),
}

impl std::fmt::Display for OpenError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            OpenError::Read(e) => write!(f, "{e}"),
            OpenError::Broken(e, 1) => write!(f, "This project is damaged ({e})"),
            OpenError::Broken(e, n) => write!(f, "This project is damaged ({e} And {} more.)", n - 1),
        }
    }
}

impl Project {
    /// An empty landscape with one domain.
    pub fn empty(name: &str, domain: &str) -> Project {
        let time = now_ms();
        let (d, r) = (new_id(), new_id());
        let landscape =
            Landscape { id: new_id(), name: name.into(), default_domain: Some(d.clone()), created: time, updated: time, ..Default::default() };
        let mut model = Model { landscape: Arc::new(landscape), ..Default::default() };
        for r in domain_records(&d, &r, domain, 0.0) {
            let done = {
                let id = r.id().to_string();
                model.set(r.kind(), &id, Some(r))
            };
            debug_assert!(done);
        }
        Project {
            id: new_id(),
            revision: 0,
            model,
            files: Files::new(),
            versions: vec![],
            drafts: vec![],
            journal: vec![],
            schedule: None,
            releases: vec![],
            memories: vec![],
            looks: vec![],
            dashboards: vec![],
            extra: Default::default(),
        }
    }
}

/// A domain and the root that goes with it.
pub fn domain_records(id: &str, root: &str, name: &str, order: f64) -> [Record; 2] {
    let d = Domain { id: id.into(), name: name.into(), root: root.into(), order, ..Default::default() };
    let r = Object { id: root.into(), kind: ObjectKind::Root, domain: id.into(), ..Default::default() };
    [Record::Domain(Arc::new(d)), Record::Object(Arc::new(r))]
}

/// No two sessions of a run of the app have the same, and none has it again after something was taken out of its past.
fn next_number() -> u64 {
    static LAST: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    LAST.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

impl Session {
    /// A project that isn't in a file yet.
    pub fn new(project: Project) -> Session {
        let graph = Arc::new(Graph::new(&project.model));
        Session { project, graph, fitted: None, path: None, steps: HashMap::new(), showing: Showing::Current, look: 0, state: 0, last_state: 0, saved: None, author: String::new(), user: Id::new(), number: next_number(), last_problem: None, mirror: None, given: None }
    }

    pub fn read(text: &str) -> Result<Session, OpenError> {
        let project = Project::parse(text).map_err(OpenError::Read)?;
        let problems = project.model.problems();
        let count = problems.len();
        match problems.into_iter().next() {
            Some(e) => Err(OpenError::Broken(e, count)),
            None => Ok(Session::new(project)),
        }
    }

    /// It was read from there, or has just been written there.
    pub fn saved_to(&mut self, path: &Path) {
        self.path = Some(path.into());
        self.saved = Some(self.state);
    }

    /// What goes into the file. Images that nothing shows any more are left out, but are still here to be brought back.
    pub fn text(&self) -> String {
        let p = &self.project;
        let models = [&p.model].into_iter().chain(p.versions.iter().map(|v| &*v.model)).chain(p.drafts.iter().flat_map(|d| [&*d.base, &d.model]));
        let mut used = Files::default();
        models.for_each(|m| used.extend(files_of(m, &p.files)));
        if used.len() == p.files.len() {
            return p.to_file();
        }
        // a newer version may have use for one that this one knows nothing of
        let rest = Project { files: Files::default(), ..p.clone() }.to_file();
        used.extend(p.files.iter().filter(|(id, _)| rest.contains(&format!("\"{id}\""))).map(|(id, f)| (id.clone(), f.clone())));
        Project { files: used, ..p.clone() }.to_file()
    }

    pub fn project(&self) -> &Project {
        &self.project
    }
    /// The model that's shown: usually the current one.
    pub fn model(&self) -> &Model {
        self.model_of(&self.showing).unwrap_or(&self.project.model)
    }
    /// The current one, whatever is shown.
    pub fn current(&self) -> &Model {
        &self.project.model
    }
    /// Nothing if there's no such version or draft. It's never another one instead.
    pub fn model_of(&self, s: &Showing) -> Option<&Model> {
        match s {
            Showing::Current => Some(&self.project.model),
            Showing::Version(id) => self.version(id).map(|v| &*v.model),
            Showing::Draft(id) => self.draft(id).map(|d| &d.model),
            Showing::Base(id) => self.draft(id).map(|d| &*d.base),
        }
    }
    pub fn version(&self, id: &str) -> Option<&Version> {
        self.project.versions.iter().find(|v| v.id == id)
    }
    pub fn draft(&self, id: &str) -> Option<&Draft> {
        self.project.drafts.iter().find(|d| d.id == id)
    }
    fn draft_mut(&mut self, id: &str) -> Option<&mut Draft> {
        self.project.drafts.iter_mut().find(|d| d.id == id)
    }
    pub fn graph(&self) -> &Arc<Graph> {
        &self.graph
    }
    /// The revision of what's shown.
    pub fn revision(&self) -> u64 {
        match &self.showing {
            Showing::Current => self.project.revision,
            Showing::Version(id) => self.version(id).map_or(0, |v| v.revision),
            Showing::Draft(id) => self.draft(id).map_or(0, |d| d.revision),
            Showing::Base(id) => self.draft(id).map_or(0, |d| d.base_revision),
        }
    }
    /// Tells whether anything changed since, also after taking steps back.
    pub fn state(&self) -> u64 {
        // the states of what else was shown are others
        self.state | self.look << 40
    }
    /// Together with a revision or a state, this tells what something was worked out from.
    pub fn number(&self) -> u64 {
        self.number
    }
    /// A copy of what a server has is never to be saved: what's done to it is sent.
    pub fn is_dirty(&self) -> bool {
        if self.mirror.is_some() {
            return false;
        }
        self.saved != Some(self.state)
    }
    /// Counts as changed from now on, such as after a crash or when its file is gone.
    pub fn mark_unsaved(&mut self) {
        self.saved = None;
    }

    /// Adds images. They're only written if something shows them.
    pub fn add_files(&mut self, files: &Files) {
        for (id, f) in files {
            self.project.files.entry(id.clone()).or_insert_with(|| f.clone());
        }
    }

    /// Notes what's in view on a diagram. That's no change: it's only saved along with one, and isn't undone.
    pub fn set_camera(&mut self, diagram: &str, camera: Camera) {
        let m = match &self.showing {
            Showing::Current => &mut self.project.model,
            Showing::Draft(id) => match self.project.drafts.iter_mut().find(|d| d.id == *id && d.status == DraftStatus::InProgress) {
                Some(d) => &mut d.model,
                None => return,
            },
            // these stay as they are
            _ => return,
        };
        if let Some(d) = m.diagrams.get_mut(diagram) {
            Arc::make_mut(d).camera = Some(camera);
        }
    }

    fn next_state(&mut self) -> u64 {
        self.last_state += 1;
        self.last_state
    }

    // ------------------------------------------------------------ what's shown

    pub fn showing(&self) -> &Showing {
        &self.showing
    }

    /// Shows something else. Says no if it isn't there, or can't be read as a whole.
    pub fn show(&mut self, s: Showing) -> Result<(), Error> {
        if s == self.showing {
            return Ok(());
        }
        let m = self.model_of(&s).ok_or_else(|| gone("This isn't there any more."))?;
        if let Some(e) = m.problems().into_iter().next() {
            return Err(e);
        }
        self.graph = Arc::new(Graph::new(m));
        self.showing = s;
        self.look += 1;
        Ok(())
    }

    /// Whether what's shown can be changed.
    pub fn is_read_only(&self) -> bool {
        if self.mirror.as_ref().is_some_and(|m| !m.can_change) {
            return true;
        }
        match &self.showing {
            Showing::Current => self.mirror.as_ref().is_some_and(|m| m.closed),
            Showing::Draft(id) => self.draft(id).is_none_or(|d| d.status != DraftStatus::InProgress),
            _ => true,
        }
    }

    // ----------------------------------------------------------------- changes

    /// Does something as one step. What was taken back can't be done again after that.
    pub fn run(&mut self, label: &str, diagram: Option<&str>, commands: Vec<Command>) -> Result<ChangeSet, Error> {
        let time = now_ms();
        let mut commands = commands;
        // frames fit what's in them, as a part of the same step
        if let Ok(after) = tried(self.model(), &commands, time) {
            let fits = self.fitted.as_ref().is_some_and(|g| Arc::ptr_eq(g, &self.graph));
            commands.extend(if fits { refit_after(self.model(), &after) } else { refit(&after) });
        }
        let t = Transaction { revision: self.revision(), author: self.author.clone(), time, label: label.into(), commands };
        let done = self.carry_out(&t, diagram);
        if done.is_ok() {
            self.fitted = Some(self.graph.clone());
        }
        done
    }

    /// The same for a transaction from elsewhere, which may be stale. It's for what's shown.
    pub fn carry_out(&mut self, t: &Transaction, diagram: Option<&str>) -> Result<ChangeSet, Error> {
        if self.mirror.as_ref().is_some_and(|m| !m.can_change) {
            return Err(read_only("You may only look at this landscape."));
        }
        if self.showing == Showing::Current && self.mirror.as_ref().is_some_and(|m| m.closed) {
            return Err(read_only("This landscape is only changed by proposals."));
        }
        let before = self.model().clone();
        let set = match self.showing.clone() {
            Showing::Current => {
                let teams = self.mirror.as_ref().and_then(|m| m.teams.clone());
                let set = run(&mut self.project.model, &mut self.project.revision, t)?;
                // the server would say the same
                if let Some(e) = teams.and_then(|t| super::locks::locks(&before, &self.project.model, &set, &t).err()) {
                    self.project.model = before;
                    self.project.revision -= 1;
                    return Err(e);
                }
                set
            }
            Showing::Draft(id) if !self.is_read_only() => {
                let d = self.draft_mut(&id).expect("it's shown");
                let t = proposed(d, t)?;
                let set = run(&mut d.model, &mut d.revision, &t)?;
                d.updated = t.time;
                if !t.author.is_empty() && !d.contributors.contains(&t.author) {
                    d.contributors.push(t.author.clone());
                }
                set
            }
            Showing::Draft(_) => return Err(read_only("This proposal is closed, so it can't be changed.")),
            _ => return Err(read_only("This is how it once was, so it can't be changed.")),
        };
        if set.changes.is_empty() {
            return Ok(set);
        }
        if self.showing == Showing::Current {
            self.note(&before, &set, "", &t.author, t.time, &t.label);
        }
        if self.mirror.is_some() {
            let draft = if let Showing::Draft(d) = &self.showing { Some(d.clone()) } else { None };
            self.queue_up(new_id(), Deed::Change { draft, label: t.label.clone(), commands: t.commands.clone() }, before);
        }
        self.stepped_to(set.clone(), &t.label, diagram, Aside::default());
        Ok(set)
    }

    /// Has what's shown be another model, as one step. It has to be whole, and is one that was made from this one.
    pub fn become_model(&mut self, new: Model, label: &str, author: &str, time: i64) -> Result<ChangeSet, Error> {
        if self.is_read_only() {
            return Err(read_only("This can't be changed."));
        }
        if let Some(e) = new.problems().into_iter().next() {
            return Err(e);
        }
        let before = self.model().clone();
        let mut set = history::diff(&before, &new);
        if set.changes.is_empty() {
            return Ok(set);
        }
        match self.showing.clone() {
            Showing::Draft(id) => {
                let d = self.draft_mut(&id).expect("it's shown");
                (d.model, d.updated) = (new, time);
                d.revision += 1;
                if !author.is_empty() && !d.contributors.iter().any(|c| c == author) {
                    d.contributors.push(author.into());
                }
            }
            _ => {
                self.project.model = new;
                self.project.revision += 1;
            }
        }
        set.revision = self.revision();
        if self.showing == Showing::Current {
            self.note(&before, &set, "", author, time, label);
        }
        self.stepped_to(set.clone(), label, None, Aside::default());
        Ok(set)
    }

    /// Does something to the current model, whatever is shown. For those who can't see what is.
    pub fn carry_out_on_current(&mut self, t: &Transaction, diagram: Option<&str>) -> Result<ChangeSet, Error> {
        let shown = std::mem::take(&mut self.showing);
        let done = self.carry_out(t, diagram);
        self.showing = shown;
        self.graph = Arc::new(Graph::new(self.model()));
        done
    }

    fn note(&mut self, before: &Model, set: &ChangeSet, op: &str, author: &str, time: i64, label: &str) {
        let d = history::Deed { author, time, revision: self.project.revision, op, label };
        let e = history::entry(before, &self.project.model, set, d, new_id());
        self.project.journal.push(e);
    }

    /// Notes something that isn't a change of the model, about a version or a draft.
    fn note_about(&mut self, op: &str, kind: &str, id: &str, name: &str) {
        // all people read the history, so what one of them keeps to themselves isn't in it
        if kind == "draft" && self.draft(id).is_some_and(|d| review::private_to(d).is_some()) {
            self.state = self.next_state();
            return;
        }
        let clean = super::exchange::without_secrets;
        let subject = Subject { kind: kind.into(), id: id.into(), name: clean(name), ..Default::default() };
        self.project.journal.push(JournalEntry {
            id: new_id(),
            time: now_ms(),
            author: self.author.clone(),
            revision: self.project.revision,
            op: op.into(),
            subject: Some(subject),
            ..Default::default()
        });
        self.state = self.next_state();
    }

    fn stepped_to(&mut self, set: ChangeSet, label: &str, diagram: Option<&str>, aside: Aside) {
        let before = self.state;
        self.state = self.next_state();
        self.graph = Arc::new(Graph::new(self.model()));
        let after = self.state;
        let s = self.steps.entry(self.showing.clone()).or_default();
        s.redo.clear();
        s.undo.push(Done { label: label.into(), set, before, after, diagram: diagram.map(Into::into), aside });
        if s.undo.len() > STEPS {
            s.undo.remove(0);
        }
    }

    pub fn can_undo(&self) -> Option<&str> {
        self.steps.get(&self.showing)?.undo.last().filter(|_| !self.is_read_only()).map(|d| d.label.as_str())
    }
    /// What the step did that would be taken back next.
    pub fn last_step(&self) -> Option<&ChangeSet> {
        self.steps.get(&self.showing)?.undo.last().map(|d| &d.set)
    }
    pub fn can_redo(&self) -> Option<&str> {
        let d = self.steps.get(&self.showing)?.redo.last().filter(|_| !self.is_read_only())?;
        // a draft that was gone on with has more in it than was merged then
        let same = |(id, revision): (Id, u64)| self.draft(&id).is_some_and(|x| x.revision == revision && x.status == DraftStatus::InProgress);
        d.aside.merged.clone().is_none_or(same).then_some(d.label.as_str())
    }

    /// Takes the last step back, and says what diagram it was done on.
    pub fn undo(&mut self) -> Option<Option<Id>> {
        self.can_undo()?;
        let d = self.steps.get_mut(&self.showing)?.undo.pop()?;
        if self.mirror.is_some() {
            return Some(self.stepped_in_mirror(d, true));
        }
        Some(self.stepped(d, true))
    }

    pub fn redo(&mut self) -> Option<Option<Id>> {
        self.can_redo()?;
        let d = self.steps.get_mut(&self.showing)?.redo.pop()?;
        if self.mirror.is_some() {
            return Some(self.stepped_in_mirror(d, false));
        }
        Some(self.stepped(d, false))
    }

    /// Others may have changed something since, so only one's own part of it is taken back, as a change like any other. What
    /// came of it is in `last_problem` if it doesn't fit any more.
    fn stepped_in_mirror(&mut self, d: Done, back: bool) -> Option<Id> {
        self.last_problem = match self.step_mirrored(&d.set, &d.label, back) {
            Ok(true) => None,
            Ok(false) => Some("Others changed this since, so nothing of yours is left to take back.".into()),
            Err(e) => Some(e.message),
        };
        let diagram = d.diagram.clone().filter(|d| self.model().diagrams.contains_key(d));
        if self.last_problem.is_none() {
            let s = self.steps.entry(self.showing.clone()).or_default();
            if back { s.redo.push(d) } else { s.undo.push(d) }
        }
        diagram
    }

    pub(super) fn steps_apart(&mut self) -> Steps {
        std::mem::take(self.steps.entry(self.showing.clone()).or_default())
    }

    pub(super) fn steps_again(&mut self, s: Steps) {
        self.steps.insert(self.showing.clone(), s);
    }

    /// Has all of it be another state of the same project, in which others did something. What's in view stays, and so do the
    /// steps, which are only taken back as far as they're still one's own.
    pub(super) fn become_project(&mut self, mut p: Project) {
        let views = |m: &mut Model, old: &Model| {
            for (id, d) in &old.diagrams {
                if let Some(c) = &d.camera
                    && let Some(n) = m.diagrams.get_mut(id)
                {
                    Arc::make_mut(n).camera = Some(c.clone());
                }
            }
        };
        views(&mut p.model, &self.project.model);
        for d in &mut p.drafts {
            if let Some(o) = self.project.drafts.iter().find(|o| o.id == d.id) {
                views(&mut d.model, &o.model);
            }
        }
        p.files = std::mem::take(&mut self.project.files);
        self.project = p;
        if self.model_of(&self.showing.clone()).is_none() {
            // a proposal or version that somebody deleted
            self.showing = Showing::Current;
            self.look += 1;
        }
        self.state = self.next_state();
        self.graph = Arc::new(Graph::new(self.model()));
    }

    fn stepped(&mut self, mut d: Done, back: bool) -> Option<Id> {
        let (from, to) = if back { (d.after, d.before) } else { (d.before, d.after) };
        // it's only the same as before if nothing else was done to the project meanwhile
        self.state = if self.state == from { to } else { self.next_state() };
        if !d.aside.releases.is_empty() || !d.aside.memories.is_empty() || !d.aside.others.is_empty() {
            for (before, after) in &d.aside.releases {
                self.put_release(if back { (after, before) } else { (before, after) });
            }
            for (before, after) in &d.aside.memories {
                self.put_memory(if back { (after, before) } else { (before, after) });
            }
            d.aside.others.put(&mut self.project, back);
            let s = self.steps.entry(self.showing.clone()).or_default();
            if back { s.redo.push(d) } else { s.undo.push(d) }
            return None;
        }
        match self.showing.clone() {
            Showing::Draft(id) => {
                if let Some(x) = self.draft_mut(&id) {
                    swap(&mut x.model, &d.set, back);
                    x.revision += 1;
                    x.updated = now_ms();
                }
            }
            _ => {
                let merged = d.aside.merged.as_ref().map(|m| m.0.clone());
                let before = self.project.model.clone();
                swap(&mut self.project.model, &d.set, back);
                self.project.revision += 1;
                if let Some(x) = merged.and_then(|id| self.draft_mut(&id)) {
                    x.status = if back { DraftStatus::InProgress } else { DraftStatus::Merged };
                }
                for v in &mut d.aside.versions {
                    if let Some(i) = self.project.versions.iter().position(|x| x.id == v.id) {
                        // with the name it has by now
                        *v = self.project.versions.remove(i);
                    }
                    if !back {
                        self.project.versions.push(v.clone());
                    }
                }
                let mut set = d.set.clone();
                if back {
                    set.changes.iter_mut().for_each(|c| std::mem::swap(&mut c.before, &mut c.after));
                }
                let author = self.author.clone();
                self.note(&before, &set, if back { "undo" } else { "redo" }, &author, now_ms(), &d.label);
            }
        }
        self.graph = Arc::new(Graph::new(self.model()));
        let diagram = d.diagram.clone().filter(|d| self.model().diagrams.contains_key(d));
        let s = self.steps.entry(self.showing.clone()).or_default();
        if back { s.redo.push(d) } else { s.undo.push(d) }
        diagram
    }

    /// Whatever isn't a change of a model is sent as what was asked for.
    fn sent_as(&mut self, deed: Deed) {
        if self.mirror.is_none() {
            return;
        }
        let before = self.project.model.clone();
        // it's the server that puts all of a model in another's place, so that's not taken back step by step
        if matches!(deed, Deed::Revert { .. } | Deed::Merge { .. }) {
            self.steps.remove(&Showing::Current);
        }
        self.queue_up(new_id(), deed, before);
    }

    // ---------------------------------------------------------------- versions

    fn version_now(&self, name: &str, notes: &str) -> Version {
        Version {
            id: self.given.clone().unwrap_or_else(new_id),
            name: name.into(),
            notes: notes.into(),
            author: self.author.clone(),
            time: now_ms(),
            revision: self.project.revision,
            model: Arc::new(self.project.model.clone()),
            extra: Default::default(),
        }
    }

    /// Keeps the current model as it is now. Gives the id of the version.
    pub fn keep_version(&mut self, name: &str, notes: &str) -> Id {
        let v = self.version_now(name, notes);
        let id = v.id.clone();
        self.project.versions.push(v);
        self.note_about("version", "version", &id, name);
        self.sent_as(Deed::KeepVersion { id: Some(id.clone()), name: name.into(), notes: notes.into() });
        id
    }

    /// Only the name and the notes of a version can change.
    pub fn describe_version(&mut self, id: &str, name: &str, notes: &str) -> Result<(), Error> {
        let v = self.project.versions.iter_mut().find(|v| v.id == id).ok_or_else(|| gone("This version isn't there any more."))?;
        if (v.name.as_str(), v.notes.as_str()) != (name, notes) {
            (v.name, v.notes) = (name.into(), notes.into());
            self.state = self.next_state();
            self.sent_as(Deed::DescribeVersion { version: id.into(), name: name.into(), notes: notes.into() });
        }
        Ok(())
    }

    pub fn delete_version(&mut self, id: &str) -> Result<(), Error> {
        let i = self.project.versions.iter().position(|v| v.id == id).ok_or_else(|| gone("This version isn't there any more."))?;
        if self.showing == Showing::Version(id.into()) {
            self.show(Showing::Current)?;
        }
        let v = self.project.versions.remove(i);
        self.note_about("delete", "version", id, &v.name);
        self.sent_as(Deed::DeleteVersion { version: id.into() });
        Ok(())
    }

    /// Goes back to a version. How it is now is kept as another one, and the version itself stays as it is. Decisions stay
    /// too, as what was decided since was still decided.
    pub fn revert(&mut self, id: &str, reason: &str) -> Result<ChangeSet, Error> {
        if reason.trim().is_empty() {
            return Err(Error { code: Code::EmptyName, message: "Going back needs a reason.".into(), id: id.into(), field: "reason".into() });
        }
        let v = self.version(id).cloned().ok_or_else(|| gone("This version isn't there any more."))?;
        let new = with_decisions(&v.model, &self.project.model);
        if let Some(e) = new.problems().into_iter().next() {
            return Err(e);
        }
        let set = history::diff(&self.project.model, &new);
        if set.changes.is_empty() {
            return Ok(set);
        }
        let head = self.version_now(&format!("Before going back to {}", v.name), reason);
        self.project.versions.push(head.clone());
        let kept = head.id.clone();
        let deed = Deed::Revert { id: Some(kept.clone()), version: id.into(), reason: reason.into() };
        let done = self.replace(new, set, "revert", &format!("Go back to {}", v.name), reason, Aside { versions: vec![head], ..Default::default() })?;
        // names can change and be there twice, so it also says which ones it was
        if let Some(e) = self.project.journal.last_mut() {
            e.extra.extend([("version".to_string(), json!(id)), ("kept".to_string(), json!(kept))]);
        }
        self.sent_as(deed);
        Ok(done)
    }

    /// Has the current model be another one, as one step.
    fn replace(&mut self, new: Model, mut set: ChangeSet, op: &str, label: &str, detail: &str, aside: Aside) -> Result<ChangeSet, Error> {
        self.show(Showing::Current)?;
        let before = std::mem::replace(&mut self.project.model, new);
        self.project.revision += 1;
        set.revision = self.project.revision;
        let author = self.author.clone();
        self.note(&before, &set, op, &author, now_ms(), label);
        if let Some(e) = self.project.journal.last_mut().filter(|_| !detail.is_empty()) {
            e.extra.insert("reason".into(), json!(super::exchange::without_secrets(detail)));
        }
        self.stepped_to(set.clone(), label, None, aside);
        Ok(set)
    }

    // ---------------------------------------------------------------- releases

    /// Adds, changes and takes away releases in a file, as one step. None has the id of another one. On a server they aren't kept in here.
    pub fn change_releases(&mut self, label: &str, put: Vec<Release>, gone: &[Id]) -> Result<(), Error> {
        if self.mirror.is_some() || self.showing != Showing::Current {
            return Err(read_only("Releases are only changed next to how things are now."));
        }
        let was = |id: &str| self.project.releases.iter().find(|r| r.id == id).cloned();
        let mut steps: Vec<(Option<Release>, Option<Release>)> = gone.iter().filter_map(|i| Some((Some(was(i)?), None))).collect();
        for mut r in put {
            let before = was(&r.id);
            // what somebody else did to it since stays unknown here, so the times are its own
            r.updated = now_ms();
            r.created = before.as_ref().map_or(r.updated, |b| b.created);
            if before.as_ref().is_none_or(|b| Release { updated: b.updated, ..r.clone() } != *b) {
                steps.push((before, Some(r)));
            }
        }
        let new = steps.iter().filter(|s| s.0.is_none()).count();
        let left = self.project.releases.len() - steps.iter().filter(|s| s.1.is_none()).count();
        if new > 0 && left + new > MOST_IN_FILE {
            return Err(Error { code: Code::InvalidField, message: format!("A file has {MOST_IN_FILE} releases at most. Delete old ones first."), id: Id::new(), field: "releases".into() });
        }
        if steps.is_empty() {
            return Ok(());
        }
        steps.iter().for_each(|(a, b)| self.put_release((a, b)));
        self.stepped_to(ChangeSet { revision: self.revision(), changes: vec![] }, label, None, Aside { releases: steps, ..Default::default() });
        Ok(())
    }

    /// Has one be as it is in the second place, if it's there or not.
    fn put_release(&mut self, (from, to): (&Option<Release>, &Option<Release>)) {
        let Some(id) = from.as_ref().or(to.as_ref()).map(|r| r.id.clone()) else { return };
        let all = &mut self.project.releases;
        match (all.iter().position(|r| r.id == id), to) {
            (Some(i), Some(r)) => all[i] = r.clone(),
            (Some(i), None) => drop(all.remove(i)),
            (None, Some(r)) => all.push(r.clone()),
            (None, None) => {}
        }
    }

    // ---------------------------------------------------------------- memories

    /// Takes in something that somebody says about a part, as one step: it's new, confirms one that's there, or takes the place of an older one.
    /// If there are some like it, nothing is done and they're told. On a server they aren't kept in here.
    pub fn remember(&mut self, new: Memory, meant: &Meant) -> Result<Heard, Error> {
        let heard = memory::hear(&self.project.memories, new, meant, now_ms()).map_err(|(field, message)| Error { code: Code::InvalidField, message, id: Id::new(), field: field.into() })?;
        match heard.clone() {
            Heard::Near(_) => {}
            Heard::New(r) => self.change_memories(&format!("Remember {}", r.title), vec![r], &[])?,
            Heard::Confirmed(r) => self.change_memories(&format!("Confirm {}", r.title), vec![r], &[])?,
            Heard::InPlaceOf(r, old) => self.change_memories(&format!("Remember {}", r.title), vec![r, *old], &[])?,
        }
        Ok(heard)
    }

    /// Adds, changes and takes away memories in a file, as one step. One that took the place of one that goes leaves that as it was before.
    pub fn change_memories(&mut self, label: &str, put: Vec<Memory>, gone: &[Id]) -> Result<(), Error> {
        if self.mirror.is_some() || self.showing != Showing::Current {
            return Err(read_only("Memories are only changed next to how things are now."));
        }
        let no = |field: &str, message: String| Error { code: Code::InvalidField, message, id: Id::new(), field: field.into() };
        let all = &self.project.memories;
        let was = |id: &str| all.iter().find(|r| r.id == id).cloned();
        let mut steps: Vec<(Option<Memory>, Option<Memory>)> = gone.iter().filter_map(|i| Some((Some(was(i)?), None))).collect();
        for r in all.iter().filter(|r| r.replaced_by.as_ref().is_some_and(|b| gone.contains(b)) && !gone.contains(&r.id)) {
            steps.push((Some(r.clone()), Some(Memory { replaced_by: None, updated: now_ms(), ..r.clone() })));
        }
        for r in put {
            if let Some((field, why)) = memory::trouble(&r) {
                return Err(no(field, why));
            }
            let before = was(&r.id);
            if before.as_ref() != Some(&r) {
                steps.push((before, Some(r)));
            }
        }
        let new = steps.iter().filter(|s| s.0.is_none()).count();
        let left = all.len() - steps.iter().filter(|s| s.1.is_none()).count();
        if new > 0 && left + new > memory::MOST_IN_FILE {
            return Err(no("memories", format!("A file has {} memories at most. Delete some that aren't needed first.", memory::MOST_IN_FILE)));
        }
        if steps.is_empty() {
            return Ok(());
        }
        steps.iter().for_each(|(a, b)| self.put_memory((a, b)));
        self.stepped_to(ChangeSet { revision: self.revision(), changes: vec![] }, label, None, Aside { memories: steps, ..Default::default() });
        Ok(())
    }

    fn put_memory(&mut self, (from, to): (&Option<Memory>, &Option<Memory>)) {
        let Some(id) = from.as_ref().or(to.as_ref()).map(|r| r.id.clone()) else { return };
        let all = &mut self.project.memories;
        match (all.iter().position(|r| r.id == id), to) {
            (Some(i), Some(r)) => all[i] = r.clone(),
            (Some(i), None) => drop(all.remove(i)),
            (None, Some(r)) => all.push(r.clone()),
            (None, None) => {}
        }
    }

    pub fn schedule(&self) -> schedule::Schedule {
        self.project.schedule.clone().unwrap_or_default()
    }

    pub fn set_schedule(&mut self, s: schedule::Schedule) {
        if self.schedule() != s {
            self.project.schedule = Some(s.clone());
            self.state = self.next_state();
            self.sent_as(Deed::Plan { schedule: s });
        }
    }

    /// Keeps a version if one is due at this time. Gives its id.
    pub fn keep_due<Z: chrono::TimeZone>(&mut self, now: &chrono::DateTime<Z>, name: impl Fn(&str) -> String) -> Option<Id> {
        let mut s = self.schedule();
        let day = s.due(now)?;
        s.last = Some(day.clone());
        self.project.schedule = Some(s);
        let author = std::mem::take(&mut self.author);
        let id = self.keep_version(&name(&day), "");
        self.author = author;
        let v = self.project.versions.last_mut().expect("just kept");
        v.extra.insert(schedule::FOR.into(), json!(day));
        Some(id)
    }

    // ------------------------------------------------------------------ drafts

    /// Starts a proposal from how it is now. Gives its id.
    pub fn new_draft(&mut self, name: &str, description: &str) -> Id {
        self.begin_draft(name, description, false)
    }

    /// The same for one that nobody else sees yet. Where nobody has an id it's one like any other.
    pub fn new_private_draft(&mut self, name: &str, description: &str) -> Id {
        self.begin_draft(name, description, !self.user.is_empty())
    }

    /// Has everybody see a proposal. After that nobody can make it private again, as others know it.
    pub fn show_draft(&mut self, id: &str, time: i64) -> Result<(), Error> {
        let d = self.draft_mut(id).ok_or_else(|| gone("This proposal isn't there any more."))?;
        if review::reveal(d, time) {
            let name = d.name.clone();
            self.note_about("draft", "draft", id, &name);
            self.sent_as(Deed::ShowDraft { draft: id.into() });
        }
        Ok(())
    }

    /// Says that a proposal that was merged just now, and that nobody else knew of, was shown at this time.
    pub(super) fn shown_at(&mut self, id: &str, time: i64) {
        if let Some(d) = self.draft_mut(id) {
            review::shown_at(d, time);
        }
    }

    fn begin_draft(&mut self, name: &str, description: &str, private: bool) -> Id {
        let time = now_ms();
        let mut d = Draft {
            id: self.given.clone().unwrap_or_else(new_id),
            name: name.into(),
            description: description.into(),
            author: self.author.clone(),
            status: DraftStatus::InProgress,
            base_revision: self.project.revision,
            base: Arc::new(self.project.model.clone()),
            revision: self.project.revision,
            model: self.project.model.clone(),
            contributors: Some(self.author.clone()).filter(|a| !a.is_empty()).into_iter().collect(),
            created: time,
            updated: time,
            extra: Default::default(),
        };
        let id = d.id.clone();
        if private {
            review::hide(&mut d, &self.user);
        }
        self.project.drafts.push(d);
        self.note_about("draft", "draft", &id, name);
        let (new, name, description) = (Some(id.clone()), name.to_string(), description.to_string());
        self.sent_as(if private { Deed::NewPrivateDraft { id: new, name, description } } else { Deed::NewDraft { id: new, name, description } });
        id
    }

    pub fn describe_draft(&mut self, id: &str, name: &str, description: &str) -> Result<(), Error> {
        let d = self.draft_mut(id).ok_or_else(|| gone("This proposal isn't there any more."))?;
        if (d.name.as_str(), d.description.as_str()) != (name, description) {
            (d.name, d.description) = (name.into(), description.into());
            self.state = self.next_state();
            self.sent_as(Deed::DescribeDraft { draft: id.into(), name: name.into(), description: description.into() });
        }
        Ok(())
    }

    /// Closes a draft without merging it, or takes it up again. What was merged stays that.
    pub fn archive_draft(&mut self, id: &str, archived: bool) -> Result<(), Error> {
        let d = self.draft_mut(id).ok_or_else(|| gone("This proposal isn't there any more."))?;
        if d.status == DraftStatus::Merged {
            return Err(read_only("This proposal was merged already."));
        }
        let to = if archived { DraftStatus::Archived } else { DraftStatus::InProgress };
        if d.status != to {
            d.status = to;
            let name = d.name.clone();
            self.note_about(if archived { "archive" } else { "reopen" }, "draft", id, &name);
            self.sent_as(Deed::ArchiveDraft { draft: id.into(), archived });
        }
        Ok(())
    }

    pub fn delete_draft(&mut self, id: &str) -> Result<(), Error> {
        let i = self.project.drafts.iter().position(|d| d.id == id).ok_or_else(|| gone("This proposal isn't there any more."))?;
        let private = review::private_to(&self.project.drafts[i]).is_some();
        if matches!(&self.showing, Showing::Draft(d) | Showing::Base(d) if d == id) {
            self.show(Showing::Current)?;
        }
        let d = self.project.drafts.remove(i);
        self.steps.remove(&Showing::Draft(id.into()));
        match private {
            true => self.state = self.next_state(),
            false => self.note_about("delete", "draft", id, &d.name),
        }
        self.sent_as(Deed::DeleteDraft { draft: id.into() });
        Ok(())
    }

    /// What merging a draft would make of the current model.
    pub fn merged(&self, id: &str, choices: &merge::Choices) -> Result<merge::Merged, Error> {
        let d = self.draft(id).ok_or_else(|| gone("This proposal isn't there any more."))?;
        Ok(merge::merge(d, &self.project.model, choices))
    }

    /// Puts a draft into the current model, as one step, and keeps the outcome as a version. `reviewed` are the revisions of
    /// the model and of the draft that the user looked at. If there are newer ones, it's to be looked at again.
    pub fn merge_draft(&mut self, id: &str, choices: &merge::Choices, reviewed: (u64, u64)) -> Result<ChangeSet, Error> {
        let d = self.draft(id).cloned().ok_or_else(|| gone("This proposal isn't there any more."))?;
        if d.status != DraftStatus::InProgress {
            return Err(read_only("This proposal is closed, so it can't be merged."));
        }
        if reviewed != (self.project.revision, d.revision) {
            return Err(Error { code: Code::Stale, message: "Something was changed since you looked at it.".into(), id: id.into(), field: String::new() });
        }
        let m = self.merged(id, choices)?;
        if let Some(c) = m.conflicts.iter().find(|c| c.choice.is_none()) {
            let message = format!("“{}” still has to be decided.", c.name);
            return Err(Error { code: Code::Stale, message, id: c.at.id.clone(), field: c.at.field.clone() });
        }
        if let Some(e) = m.model.problems().into_iter().next() {
            return Err(e);
        }
        let set = history::diff(&self.project.model, &m.model);
        self.show(Showing::Current)?;
        let x = self.draft_mut(id).expect("it's there");
        x.status = DraftStatus::Merged;
        // everybody sees what came of it
        review::reveal(x, now_ms());
        let after = Version { revision: self.project.revision + 1, model: Arc::new(m.model.clone()), ..self.version_now(&d.name, &d.description) };
        let after = Version { extra: [("draft".to_string(), json!(id))].into_iter().collect(), ..after };
        self.project.versions.push(after.clone());
        let deed = Deed::Merge { id: Some(after.id.clone()), draft: id.into(), choices: super::shared::to_list(choices), reviewed };
        let done = self.replace(m.model, set, "merge", &format!("Merge {}", d.name), "", Aside { merged: Some((id.into(), d.revision)), versions: vec![after], ..Default::default() })?;
        self.sent_as(deed);
        Ok(done)
    }

    /// All there is to it, to bring it back if it can't be saved.
    pub fn kept(&self) -> Kept {
        Kept { project: self.project.clone(), state: self.state, showing: self.showing.clone(), steps: self.steps.get(&Showing::Current).map(|s| (s.undo.clone(), s.redo.clone())).unwrap_or_default() }
    }

    pub fn bring_back(&mut self, k: Kept) {
        self.project = k.project;
        self.state = k.state;
        self.showing = k.showing;
        self.look += 1;
        self.graph = Arc::new(Graph::new(self.model()));
        let s = self.steps.entry(Showing::Current).or_default();
        (s.undo, s.redo) = k.steps;
        self.number = next_number();
    }
}

/// A project as it was at some time.
pub struct Kept {
    project: Project,
    state: u64,
    showing: Showing,
    steps: (Vec<Done>, Vec<Done>),
}

fn gone(message: &str) -> Error {
    Error { code: Code::NotFound, message: message.into(), id: String::new(), field: String::new() }
}

fn read_only(message: &str) -> Error {
    Error { code: Code::ReadOnly, message: message.into(), id: String::new(), field: String::new() }
}

/// An older model with the decisions of today. What they're about may be gone, which they can stand.
fn with_decisions(old: &Model, now: &Model) -> Model {
    let mut m = Model { decisions: now.decisions.clone(), ..old.clone() };
    // a document can't stand that
    let lost = |d: &&Arc<super::Document>| d.decisions.iter().any(|i| !now.decisions.contains_key(i));
    for id in m.documents.values().filter(lost).map(|d| d.id.clone()).collect::<Vec<_>>() {
        Arc::make_mut(m.documents.get_mut(&id).expect("just seen")).decisions.retain(|i| now.decisions.contains_key(i));
    }
    m
}

/// What a draft makes of a transaction: whatever it adds is there in the future, and what's there already stays what and
/// where it is, as others go by that.
pub(super) fn proposed(d: &Draft, t: &Transaction) -> Result<Transaction, Error> {
    let mut t = t.clone();
    for c in &mut t.commands {
        match c {
            Command::Put { record: Record::Object(o) } if o.status == Status::Live && !matches!(o.kind, ObjectKind::Group | ObjectKind::Root) => {
                Arc::make_mut(o).status = Status::Future;
            }
            Command::Put { record: Record::Connection(c) } if c.status == Status::Live => Arc::make_mut(c).status = Status::Future,
            Command::Patch { kind: Kind::Object, id, fields } if fields.contains_key("kind") && d.base.objects.contains_key(id) => {
                let message = "The type of something that's there already can't be changed in a proposal.";
                return Err(Error { code: Code::ReadOnly, message: message.into(), id: id.clone(), field: "kind".into() });
            }
            Command::Move { object, .. } if d.base.objects.contains_key(object) => {
                let message = "Something that's there already can't go elsewhere in a proposal.";
                return Err(Error { code: Code::ReadOnly, message: message.into(), id: object.clone(), field: "parent".into() });
            }
            _ => {}
        }
    }
    Ok(t)
}
