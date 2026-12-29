//! A project while it's open: one model for all tabs that show it, with its history and its file.

use super::files_of;
use super::{
    Camera, ChangeSet, Command, Domain, Error, Graph, Id, Landscape, Model, Object, ObjectKind, Project, ReadError, Record,
    Transaction, refit, run, swap, tried,
};
use crate::model::{Files, new_id, now_ms};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// As in a drawing.
const STEPS: usize = 500;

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
}

#[derive(Debug)]
pub struct Session {
    project: Project,
    graph: Arc<Graph>,
    pub path: Option<PathBuf>,
    undo: Vec<Done>,
    redo: Vec<Done>,
    /// The state it's in now. Taking a step back leads to the one before again.
    state: u64,
    last_state: u64,
    /// The state that's in the file.
    saved: Option<u64>,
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

impl Session {
    /// A project that isn't in a file yet.
    pub fn new(project: Project) -> Session {
        let graph = Arc::new(Graph::new(&project.model));
        Session { project, graph, path: None, undo: vec![], redo: vec![], state: 0, last_state: 0, saved: None }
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
    pub fn model(&self) -> &Model {
        &self.project.model
    }
    pub fn graph(&self) -> &Arc<Graph> {
        &self.graph
    }
    pub fn revision(&self) -> u64 {
        self.project.revision
    }
    /// Tells whether anything changed since, also after taking steps back.
    pub fn state(&self) -> u64 {
        self.state
    }
    pub fn is_dirty(&self) -> bool {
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
        if let Some(d) = self.project.model.diagrams.get_mut(diagram) {
            Arc::make_mut(d).camera = Some(camera);
        }
    }

    fn next_state(&mut self) -> u64 {
        self.last_state += 1;
        self.last_state
    }

    /// Does something as one step. What was taken back can't be done again after that.
    pub fn run(&mut self, label: &str, diagram: Option<&str>, commands: Vec<Command>) -> Result<ChangeSet, Error> {
        let time = now_ms();
        let mut commands = commands;
        // frames fit what's in them, as a part of the same step
        if let Ok(after) = tried(&self.project.model, &commands, time) {
            commands.extend(refit(&after));
        }
        let t = Transaction {
            revision: self.project.revision,
            author: String::new(),
            time,
            label: label.into(),
            commands,
        };
        self.carry_out(&t, diagram)
    }

    /// The same for a transaction from elsewhere, which may be stale.
    pub fn carry_out(&mut self, t: &Transaction, diagram: Option<&str>) -> Result<ChangeSet, Error> {
        let set = run(&mut self.project.model, &mut self.project.revision, t)?;
        if set.changes.is_empty() {
            return Ok(set);
        }
        let before = self.state;
        self.state = self.next_state();
        self.graph = Arc::new(Graph::new(&self.project.model));
        self.redo.clear();
        self.undo.push(Done {
            label: t.label.clone(),
            set: set.clone(),
            before,
            after: self.state,
            diagram: diagram.map(Into::into),
        });
        if self.undo.len() > STEPS {
            self.undo.remove(0);
        }
        Ok(set)
    }

    pub fn can_undo(&self) -> Option<&str> {
        self.undo.last().map(|d| d.label.as_str())
    }
    pub fn can_redo(&self) -> Option<&str> {
        self.redo.last().map(|d| d.label.as_str())
    }

    /// Takes the last step back, and says what diagram it was done on.
    pub fn undo(&mut self) -> Option<Option<Id>> {
        let d = self.undo.pop()?;
        swap(&mut self.project.model, &d.set, true);
        self.state = d.before;
        Some(self.stepped(d, true))
    }

    pub fn redo(&mut self) -> Option<Option<Id>> {
        let d = self.redo.pop()?;
        swap(&mut self.project.model, &d.set, false);
        self.state = d.after;
        Some(self.stepped(d, false))
    }

    fn stepped(&mut self, d: Done, back: bool) -> Option<Id> {
        self.project.revision += 1;
        self.graph = Arc::new(Graph::new(&self.project.model));
        let diagram = d.diagram.clone().filter(|d| self.project.model.diagrams.contains_key(d));
        if back { self.redo.push(d) } else { self.undo.push(d) }
        diagram
    }
}
