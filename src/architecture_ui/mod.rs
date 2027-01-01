//! Architecture projects in the app: what's open, and the tabs that show diagrams of it.
//!
//! A project has one [`Session`], whatever number of tabs show it. A tab only has the elements that its diagram was
//! last shown with. At each quiet moment [`App::sync`] makes commands of what was changed in them.

mod ai_settings;
mod assist;
pub mod at_work;
mod autoplay;
pub mod beside;
pub mod boards;
pub mod boards_window;
mod c4;
mod canvas;
pub mod channels;
mod choose;
pub mod code;
mod connections;
pub mod contracts;
mod decisions;
pub mod delivery;
pub mod delivery_hooks;
pub mod dashboards;
#[cfg(not(target_arch = "wasm32"))]
pub mod kubectl;
pub mod runs;
mod dependencies;
mod diagrams;
mod dialogs;
pub mod digests;
mod docs;
pub mod documents;
mod drafts;
mod edges;
mod everybody;
pub mod film;
mod environments;
pub mod findings;
pub mod following;
mod filters;
mod flow_index;
mod flows;
pub mod gif;
mod give;
mod guide;
mod history;
mod import;
mod inspector;
mod knowledge;
mod landscapes;
mod lights;
mod links;
pub mod memory;
mod memory_ask;
mod memory_map;
mod mend;
pub mod motion;
mod naming;
mod navigator;
mod objects;
mod overview;
pub mod ownership;
mod pages;
pub mod pages_from;
mod playback;
mod project_check;
pub mod radar;
mod relation;
mod relations;
mod review;
pub mod reviews;
pub mod rules;
mod scores;
mod search;
mod shapes;
pub mod share_links;
pub mod sharing;
pub mod comments;
mod table;
mod tags;
pub mod tasks;
mod teams;
mod technologies;
mod templates;
pub mod timelapse;
mod told;
mod viewer;
mod ways;
pub mod webpage;
mod worked;
mod written;

pub(crate) use c4::{speak, subtype_word};
pub(crate) use relation::relation_word;
pub(crate) use canvas::{kind_icon, kind_word, shown_icon};
pub use environments::{Environments, NewEnvironment};
pub use told::Telling;
pub use ai_settings::AiSettings;
pub(crate) use assist::ASSISTS;
pub use assist::{Asking, Assist, Purpose};
pub use autoplay::{SPEEDS, time_for};
pub use choose::{Chooser, Goal};
pub use decisions::DecisionsPage;
pub use dialogs::ArchitectureDialog;
pub use everybody::Inviting;
pub use drafts::{DraftDialog, DraftsPage, Merging};
pub use history::{HistoryDialog, HistoryPage, Which};
pub use give::{Format, Giving};
pub use guide::example;
pub use import::{Importing, SAMPLE, SCHEMA};
pub use flows::{Chosen, Flows};
pub use inspector::Inspector;
use inspector::connection_name;
pub use knowledge::KnowledgeDialog;
pub use landscapes::Other;
pub use navigator::Navigator;
pub use overview::{Local, today};
pub use search::Search;
pub use flow_index::{FlowIndex, Used};
pub use pages::Page;
pub use review::Review;
pub use templates::{TEMPLATES, Template, Templates};
pub use viewer::{Layout, layout, lines};

use crate::app::{App, Recovery};
use crate::architecture::view::{self, Part, Wish};
use crate::architecture::{Camera, Command, Diagram, Id, Model, Object, OpenError, Project, Session};
use crate::editor::{Editor, Ids, same_elements};
use crate::geom::*;
use crate::lang::{fill, t, visual};
use crate::model::{Element, Scene};
use egui::Context;
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

/// A project that at least one tab shows.
pub struct Open {
    pub key: u64,
    pub session: Session,
    pub(crate) recovery: Option<Recovery>,
    /// The state that's in the recovery file.
    kept: Option<u64>,
    /// What was in the file when it was last read or written here.
    in_file: Option<u64>,
    /// If it's one that a server has.
    pub shared: Option<Box<sharing::Shared>>,
}

/// A number that's another one for another text.
fn print_of(text: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::hash::DefaultHasher::new();
    text.hash(&mut h);
    h.finish()
}

/// What a tab shows of a project.
pub struct View {
    pub project: u64,
    /// Nothing if the one it showed was deleted.
    pub diagram: Option<Id>,
    /// What's shown in place of it, if anything.
    pub page: Page,
    /// The elements as they were made from the model.
    shown: Scene,
    /// The state of the project they're from.
    state: Option<u64>,
    /// The one that was in front, if it isn't in the version or proposal that's shown now.
    missed: Option<Id>,
    /// What of the project `diagram` was last looked for in.
    shown_in: crate::architecture::Showing,
    /// The diagrams before this one, to go back to.
    trail: Vec<Id>,
    /// What an AI app did last, to take it back: the number of the session, its state after that, and who it was.
    pub(crate) agent: Option<(u64, u64, String)>,
    /// What was in view and selected on those that were left.
    left: HashMap<Id, ((Pt, f64), Ids)>,
}

impl View {
    /// Has it be made anew, whatever it shows.
    pub(crate) fn forget(&mut self) {
        self.state = None;
    }
}

/// What's open on the screen for the project in front.
#[derive(Default)]
pub struct Panels {
    pub navigator: Navigator,
    pub inspector: Inspector,
    pub(crate) diagrams: diagrams::Diagrams,
    pub(crate) dependencies: dependencies::Dependencies,
    pub motion: motion::Motion,
    pub timelapse: timelapse::Timelapses,
    pub(crate) viewer: viewer::Viewer,
    pub local: overview::Local,
    pub(crate) worked: worked::Worked,
    /// The team whose people are shown at an object.
    pub(crate) open_team: Option<Id>,
    /// How complete and how right it was the last time.
    pub(crate) scored: scores::Scored,
    /// An invitation that's on its way.
    inviting: Option<everybody::Coming>,
    pub importing: Importing,
    /// The domain that lists are about. All of them if there's none.
    pub domain: Option<Id>,
    pub chooser: Option<Chooser>,
    pub filters: filters::Filters,
    pub assist: Assist,
    pub sharing: sharing::Sharing,
    pub boards: boards::Boards,
    pub(crate) asks: ai_settings::Asks,
    pub comments: comments::Comments,
    pub links: share_links::Links,
    /// A place that's to be seen, once the diagram it's on is there.
    comments_to: Option<[f64; 2]>,
    pub flows: Flows,
    pub flow_index: FlowIndex,
    pub history: HistoryPage,
    pub drafts: DraftsPage,
    pub decisions: DecisionsPage,
    pub environments: Environments,
    pub contracts: contracts::ContractsPage,
    pub channels: channels::ChannelsPage,
    pub documents: documents::DocumentsPage,
    pub(crate) named_at: written::NamedAt,
    /// The list of what can be named in the text that's typed.
    pub naming: naming::Naming,
    /// Files that somebody chose here since the app was started, so that they can be read again.
    pub(crate) known_files: std::collections::HashSet<std::path::PathBuf>,
    /// The document that the file is for that's being chosen, and the attached file that's being saved.
    pub(crate) attach_to: Option<Id>,
    pub(crate) saving: Option<Id>,
    /// What was attached while a document is written, to be named in it.
    pub(crate) attached_now: Vec<(Id, String, bool)>,
    pub telling: Telling,
    /// How many of a node or an instance there are to be, while that's typed or dragged, and the last frame that had the field.
    pub(crate) counting: Option<(Id, u32, u64)>,
    /// Whether what differs in a version or proposal is marked on its diagrams.
    pub marks_changes: bool,
    /// When it's looked again whether a version is due.
    pub(crate) next_look: f64,
    /// Whether it was only looked at before something was shown that can't be changed.
    pub(crate) looked: Option<bool>,
    /// The rows of the history page, and what they were made for.
    pub(crate) history_rows: std::cell::RefCell<(String, Arc<Vec<history::Row>>)>,
    /// How many entries are about something.
    pub(crate) history_count: std::cell::RefCell<(String, usize)>,
    /// Differences that were worked out, by what they're of.
    pub(crate) differed: std::cell::RefCell<HashMap<String, Arc<Vec<crate::architecture::history::Difference>>>>,
    /// Where the marks are that lead into objects, by the placement.
    pub(crate) marks: Vec<(Id, egui::Rect)>,
    /// The diagrams inside an object, while its mark is pointed at.
    pub inside_list: edges::InsideList,
    /// The name that was clicked once more, where, and when.
    pub(crate) name_clicked: Option<(Id, egui::Pos2, f64)>,
    /// Whether the line that's drawn began at a button beside an object, so that the tool is only for that one.
    pub(crate) from_edge: bool,
    /// Whether the copies that turn up on the diagram are to be objects of their own.
    pub(crate) cloning: bool,
    pub objects: objects::Objects,
    pub connections: connections::Connections,
    pub tags: tags::Tags,
    pub technologies: technologies::Technologies,
    pub teams: teams::Teams,
    pub radar: radar::RadarPage,
    pub ownership: ownership::OwnershipPage,
    pub findings: findings::FindingsPage,
    pub delivery: delivery::DeliveryPage,
    pub memory: memory::MemoryPage,
    pub at_work: at_work::AtWork,
    pub runs: runs::RunsPage,
    /// Where `kubectl` is, for tests. Else it's looked for.
    pub kubectl: Option<std::path::PathBuf>,
    pub dashboards: dashboards::DashboardsPage,
    pub reviewing: reviews::Reviewing,
    pub tasks: tasks::TaskList,
    pub rules: rules::RulesPage,
    pub code: code::CodePage,
    pub lights: lights::Lights,
    /// The documentation that's being written.
    pub writing: Option<docs::Writing>,
    /// Whether the row that's chosen is to be in view next.
    pub(crate) jump_to_chosen: bool,
    /// Whether something was typed in on a page in the last frame. Escape only leaves that field then.
    pub(crate) typed: bool,
    /// The project that the pages were last shown for.
    pub(crate) paged: Option<u64>,
    /// The pictures of technologies, by their files.
    pub(crate) pictures: std::cell::RefCell<HashMap<Id, egui::TextureHandle>>,
    /// Attached files that can't be shown as one, so that they aren't unpacked for each frame.
    pub no_pictures: std::cell::RefCell<std::collections::HashSet<Id>>,
    /// How much tags and the like are used, for which model and which domain.
    pub(crate) uses: std::cell::RefCell<Option<Counted>>,
    /// What's dragged onto the canvas from a panel.
    pub(crate) carried: Option<Carried>,
}

type Counted = (Arc<crate::architecture::Graph>, Option<Id>, Arc<HashMap<Id, crate::architecture::inventory::Uses>>);

#[derive(Clone, Debug, PartialEq)]
pub enum Carried {
    Kind(crate::architecture::ObjectKind),
    Object(Id),
}

/// A map with the fields to change.
pub(crate) fn fields(v: serde_json::Value) -> serde_json::Map<String, serde_json::Value> {
    match v {
        serde_json::Value::Object(m) => m,
        _ => Default::default(),
    }
}

/// What a connection is between.
pub(crate) fn from_to(from: &str, to: &str) -> String {
    fill("arch.from_to", "{from} to {to}", &[("from", from), ("to", to)])
}

/// The kinds of objects that can be on a diagram, those that belong there first.
pub(crate) fn kinds_for(level: crate::architecture::Level) -> Vec<crate::architecture::ObjectKind> {
    use crate::architecture::{Level, ObjectKind::*};
    match level {
        Level::Landscape | Level::Context => vec![Actor, System, Group],
        Level::Code => vec![Code, Component, App, Store, System, Group],
        Level::Deployment => vec![Node, Infrastructure, Instance],
        Level::App => vec![App, Store, Actor, System, Group],
        Level::Component => vec![Component, App, Store, Actor, System, Group],
    }
}

/// What a new object of a kind is part of, when it's made on this diagram.
pub(crate) fn parent_for(m: &Model, d: &Diagram, kind: crate::architecture::ObjectKind) -> Option<Id> {
    if kind.is_deployed() {
        // an instance needs a node, which is asked for where it's put
        return d.environment.clone().filter(|_| kind != crate::architecture::ObjectKind::Instance);
    }
    // on a diagram of the whole landscape it's in the domain that's shown first
    let first = || m.landscape.default_domain.as_ref().and_then(|d| m.domains.get(d)).or(m.domains.values().next()).and_then(|d| m.objects.get(&d.root));
    let scope = m.objects.get(&d.scope).or_else(first)?;
    std::iter::once(scope.clone()).chain(m.above(&d.scope)).find(|o| kind.fits_in(o.kind)).map(|o| o.id.clone())
}

impl App {
    // -------------------------------------------------------------- projects

    fn open_index(&self, key: u64) -> Option<usize> {
        self.projects.iter().position(|p| p.key == key)
    }

    /// The project that the tab in front shows.
    pub fn session(&self) -> Option<&Session> {
        let key = self.arch.as_ref()?.project;
        Some(&self.projects[self.open_index(key)?].session)
    }

    pub fn session_mut(&mut self) -> Option<&mut Session> {
        let i = self.open_index(self.arch.as_ref()?.project)?;
        Some(&mut self.projects[i].session)
    }

    /// The diagram in front.
    pub fn diagram(&self) -> Option<Arc<Diagram>> {
        self.session()?.model().diagrams.get(self.arch.as_ref()?.diagram.as_ref()?).cloned()
    }

    /// Starts on a new project with one context diagram.
    pub fn new_project(&mut self, landscape: &str, domain: &str, diagram: &str) {
        let project = Project::empty(landscape, domain);
        let scope = project.model.domains.values().next().expect("there's one").root.clone();
        let mut project = project;
        let d = Diagram {
            id: crate::model::new_id(),
            name: diagram.into(),
            scope,
            created: crate::model::now_ms(),
            updated: crate::model::now_ms(),
            ..Default::default()
        };
        project.model.diagrams.insert(d.id.clone(), Arc::new(d));
        self.show_project(Session::new(project));
    }

    /// Shows a project in a tab of its own.
    pub(crate) fn show_project(&mut self, session: Session) {
        let key = self.projects.iter().map(|p| p.key).max().unwrap_or(0) + 1;
        let first = first_diagram(session.model());
        let mut recovery = self.new_recovery();
        if let Some(r) = &mut recovery {
            r.file.set_extension(ENDING);
        }
        self.projects.push(Open { key, session, recovery, kept: None, in_file: None, shared: None });
        self.make_room();
        // the panel takes its room before the diagram is fitted in
        if self.shown_side().is_none() && !self.view && !self.prefs.zen {
            let side = if self.side_at_left() { &mut self.canvas.left } else { &mut self.canvas.right };
            *side += crate::side::PANEL;
        }
        self.become_view(key, first);
        self.open_side(Some(crate::side::Side::Model));
    }

    /// The same for one that was left by a crash.
    pub(crate) fn show_recovered(&mut self, session: Session, recovery: Recovery) {
        self.show_project(session);
        let p = self.projects.last_mut().expect("just added");
        p.session.mark_unsaved();
        p.kept = Some(p.session.state());
        if let Some(r) = p.recovery.replace(recovery) {
            r.end();
        }
    }

    /// Has the tab in front show a diagram instead of a drawing.
    fn become_view(&mut self, project: u64, diagram: Option<Id>) {
        self.load(Editor::default(), None);
        if let Some(r) = self.recovery.take() {
            r.end();
        }
        self.arch = Some(View {
            project,
            diagram: None,
            page: Page::Diagram,
            shown: Scene::default(),
            state: None,
            missed: None,
            shown_in: Default::default(),
            trail: vec![],
            agent: None,
            left: HashMap::new(),
        });
        if let Some(d) = diagram {
            self.show_diagram(&d);
        }
    }

    /// Shows a diagram of the project in front in one more tab.
    pub fn show_diagram_in_tab(&mut self, id: &str) {
        let Some(project) = self.arch.as_ref().map(|v| v.project) else { return };
        self.settle();
        // the front may have been left with nothing by then
        self.push_tab();
        self.become_view(project, Some(id.into()));
    }

    /// Ends the projects that no tab shows any more.
    pub(crate) fn drop_projects(&mut self) {
        let shown: Vec<u64> = (0..self.tabs_len()).filter_map(|i| self.tab_project(i)).collect();
        let (keep, gone) = std::mem::take(&mut self.projects).into_iter().partition(|p| shown.contains(&p.key));
        self.projects = keep;
        let gone: Vec<Open> = gone;
        gone.iter().for_each(|p| self.close_shared(p));
        for r in gone.into_iter().filter_map(|p| p.recovery) {
            r.end();
        }
    }

    /// The project a tab is about.
    pub(crate) fn project_of_tab(&self, i: usize) -> Option<&Open> {
        self.projects.get(self.open_index(self.tab_project(i)?)?)
    }

    /// Another program or project has its file now.
    pub(crate) fn lose_file(&mut self, key: u64) {
        if let Some(i) = self.open_index(key) {
            self.projects[i].session.path = None;
            self.projects[i].session.mark_unsaved();
        }
    }

    /// Whether something was changed that the model doesn't have yet.
    pub(crate) fn has_loose_changes(&self) -> bool {
        self.arch.as_ref().is_some_and(|v| v.state.is_some() && !same_elements(self.ed.elements(), &v.shown.elements))
    }

    /// Reads a project's file. Whatever's wrong with it, it isn't touched.
    pub(crate) fn open_project(&mut self, ctx: &Context, path: &Path, text: &str) {
        let known = self.projects.iter().position(|p| p.session.path.as_deref().is_some_and(|p| crate::app::same_file(p, path)));
        if let Some(k) = known {
            let key = self.projects[k].key;
            let tab = (0..self.tabs_len()).find(|i| self.tab_project(*i) == Some(key));
            if let Some(i) = tab.filter(|_| self.arch.as_ref().is_none_or(|v| v.project != key)) {
                self.show_tab(i);
            }
            self.settle();
            // unless another program changed the file
            let s = &self.projects[k].session;
            if s.is_dirty() || s.text() == text {
                return self.remember(path);
            }
        }
        match Session::read(text) {
            Ok(mut s) => {
                s.saved_to(path);
                match known {
                    Some(k) => {
                        self.projects[k].session = s;
                        self.projects[k].kept = None;
                        self.forget_views(self.projects[k].key);
                        self.sync();
                    }
                    None => self.show_project(s),
                }
                let i = known.unwrap_or(self.projects.len().saturating_sub(1));
                if let Some(p) = self.projects.get_mut(i) {
                    p.in_file = Some(print_of(text));
                }
                self.remember(path);
            }
            Err(e) => {
                let reason = match &e {
                    OpenError::Read(e) => e.to_string(),
                    e => e.to_string(),
                };
                self.say(ctx, crate::app::cant_open(&crate::app::file_name(path), &reason));
            }
        }
    }

    /// Writes the project to a file.
    pub(crate) fn write_project(&mut self, path: &Path) -> std::io::Result<()> {
        if self.shared().is_some() {
            return Err(std::io::Error::other(t("arch.shared_no_file", "a shared landscape is on its server. Make a copy of it instead")));
        }
        self.keep_camera();
        let i = self.arch.as_ref().and_then(|v| self.open_index(v.project)).expect("only for projects");
        let p = &mut self.projects[i];
        let text = p.session.text();
        crate::app::write_file_with(path, |f| {
            std::io::Write::write_all(f, text.as_bytes())?;
            // so that not even a power cut leaves half of it
            f.sync_all()
        })?;
        p.session.saved_to(path);
        p.in_file = Some(print_of(&text));
        p.kept = None;
        if let Some(r) = &p.recovery {
            let _ = std::fs::remove_file(&r.file);
        }
        Ok(())
    }

    /// Whether the file of the project in front is still as it was read or written here. If not, somebody else has it too.
    pub(crate) fn file_is_as_known(&self) -> bool {
        let Some(p) = self.arch.as_ref().and_then(|v| self.open_index(v.project)).map(|i| &self.projects[i]) else { return false };
        let now = p.session.path.as_ref().and_then(|f| std::fs::read_to_string(f).ok());
        now.is_some_and(|t| p.in_file == Some(print_of(&t)))
    }

    /// Notes what's in view in the project, for the next time it's opened.
    fn keep_camera(&mut self) {
        let now = self.canvas.view();
        let Some(v) = &self.arch else { return };
        let mut all: Vec<(Id, (Pt, f64))> = v.left.iter().map(|(d, l)| (d.clone(), l.0)).collect();
        // before anything was drawn there's no size, so it isn't anywhere yet
        if let Some(d) = v.diagram.clone().filter(|_| self.canvas.rect.is_positive()) {
            all.push((d, now));
        }
        if let Some(s) = self.session_mut() {
            for (d, (at, zoom)) in all {
                s.set_camera(&d, Camera { scroll: at, zoom, extra: Default::default() });
            }
        }
    }

    /// Keeps a copy of unsaved projects, for after a crash.
    pub(crate) fn write_project_recovery(&mut self, now: f64) {
        for p in &mut self.projects {
            let Some(r) = &mut p.recovery else { continue };
            // a shared one is kept in its own way
            if p.shared.is_some() || now - r.at < 3.0 || !p.session.is_dirty() || p.kept == Some(p.session.state()) {
                continue;
            }
            r.at = if now.is_finite() { now } else { r.at };
            p.kept = Some(p.session.state());
            if let Err(e) = crate::app::write_file(&r.file, p.session.text().as_bytes()) {
                eprintln!("couldn't write the recovery file: {e}");
            }
        }
    }

    // -------------------------------------------------------------- diagrams

    /// Shows another diagram in this tab. It's as it was left, with what was selected.
    pub fn show_diagram(&mut self, id: &str) {
        self.settle();
        let Some(v) = &mut self.arch else { return };
        v.page = Page::Diagram;
        if v.diagram.as_deref() == Some(id) {
            return;
        }
        if let Some(before) = v.diagram.take() {
            v.left.insert(before.clone(), (self.canvas.view(), self.ed.selected.clone()));
            v.trail.push(before);
            // nobody goes back further
            if v.trail.len() > 200 {
                v.trail.remove(0);
            }
        }
        self.enter(id);
    }

    fn enter(&mut self, id: &str) {
        let camera = self.session().and_then(|s| s.model().diagrams.get(id)?.camera.clone());
        let Some(v) = &mut self.arch else { return };
        v.diagram = Some(id.into());
        v.state = None;
        let left = v.left.get(id).cloned();
        self.note_opened(id);
        self.ed.selected.clear();
        self.canvas.reset();
        self.sync();
        self.tool = crate::app::Tool::Select;
        self.architecture.chooser = None;
        match (left, camera) {
            (Some((view, selected)), _) => {
                self.canvas.show_at(view);
                self.ed.selected = selected.into_iter().filter(|i| self.ed.get(i).is_some()).collect();
            }
            (None, Some(c)) => self.canvas.show_at((c.scroll, c.zoom)),
            _ => {}
        }
    }

    pub fn can_go_back(&self) -> bool {
        self.arch.as_ref().is_some_and(|v| !v.trail.is_empty())
    }

    /// Goes to the diagram that was shown before this one.
    pub fn go_back(&mut self) {
        self.settle();
        let Some(s) = self.session() else { return };
        let there: Vec<Id> = s.model().diagrams.keys().cloned().collect();
        let view = self.canvas.view();
        let selected = self.ed.selected.clone();
        let Some(v) = &mut self.arch else { return };
        while let Some(id) = v.trail.pop() {
            if there.contains(&id) {
                if let Some(now) = v.diagram.take() {
                    v.left.insert(now, (view, selected));
                }
                return self.enter(&id);
            }
        }
    }

    /// Goes to a diagram that this one was reached through, or else to it as to any other.
    pub fn go_up_to(&mut self, id: &str) {
        let at = self.arch.as_ref().and_then(|v| v.trail.iter().rposition(|d| d == id));
        match at {
            Some(i) => {
                self.arch.as_mut().expect("has a trail").trail.truncate(i + 1);
                self.go_back();
            }
            None => self.show_diagram(id),
        }
    }

    /// Goes into an object: to the first diagram in it, or asks whether to make one.
    pub fn go_into(&mut self, object: &str) {
        self.settle();
        let Some(s) = self.session() else { return };
        // into an instance is into what it's an instance of
        let Some(o) = s.model().objects.get(object).map(|o| s.model().meant(o).clone()) else { return };
        let object = o.id.as_str();
        let Some(level) = s.model().usual_level(object) else { return };
        let chosen = self.diagram().and_then(|d| d.landings.get(object).cloned()).filter(|d| s.model().diagrams.contains_key(d));
        let first = chosen.or_else(|| s.graph().inside(s.model(), object).first().cloned());
        match first {
            Some(d) => self.show_diagram(&d),
            None if self.view => self.tell(t("arch.nothing_inside", "There's no diagram inside this yet")),
            None => self.ask_new_diagram(&o, level),
        }
    }

    // ------------------------------------------------------- keeping in step

    pub(crate) fn tell(&mut self, message: impl Into<String>) {
        self.toast = Some((message.into(), self.canvas.time + 4.0));
    }

    /// Does something to the project in front as one step.
    pub fn carry_out(&mut self, label: &str, commands: Vec<Command>) -> bool {
        self.settle();
        self.carry_out_now(label, commands)
    }

    fn carry_out_now(&mut self, label: &str, commands: Vec<Command>) -> bool {
        let diagram = self.arch.as_ref().and_then(|v| v.diagram.clone());
        let Some(s) = self.session_mut() else { return false };
        let done = s.run(label, diagram.as_deref(), commands);
        match &done {
            Ok(set) => {
                let shown = |k| matches!(k, crate::architecture::Kind::Diagram | crate::architecture::Kind::Flow);
                let diagrams = set.changes.iter().filter(|c| shown(c.kind) && c.after.is_some());
                let ids: Vec<Id> = diagrams.map(|c| c.id.clone()).collect();
                self.note_changed(&ids);
            }
            Err(e) => self.tell(visual(&e.message)),
        }
        self.refresh_view();
        done.is_ok()
    }

    /// Has the model keep what was changed on the diagram, and the diagram show what was changed in the model.
    pub fn sync(&mut self) {
        self.sync_showing();
        let Some(v) = &self.arch else { return };
        let Some(d) = self.diagram() else {
            if v.diagram.is_some() || !self.ed.elements().is_empty() {
                // the diagram is gone, or this was meant for one
                if v.diagram.is_none() {
                    self.tell_nowhere();
                }
                self.sync_nothing();
            }
            return;
        };
        let background = |s: &Scene| s.background().to_string();
        let touched = v.state.is_some()
            && (!same_elements(self.ed.elements(), &v.shown.elements) || background(&self.ed.scene) != background(&v.shown));
        if !touched {
            // once nothing is held any more, nothing is to be copied either
            let state = v.state;
            if !self.canvas.busy() {
                self.architecture.cloning = false;
            }
            if state != self.session().map(Session::state) {
                self.refresh_view();
            }
            return;
        }
        let mut a = {
            let s = self.session().expect("has a diagram");
            view::absorb(s.model(), &d, &v.shown, &self.ed.scene)
        };
        if std::mem::take(&mut self.architecture.cloning) && !a.copies.is_empty() {
            self.make_clones(&d, &mut a);
        }
        let files = self.ed.scene.files.clone();
        let placed: Vec<Id> = a
            .commands
            .iter()
            .filter_map(|c| if let Command::Place { placement, .. } = c { Some(placement.id.clone()) } else { None })
            .collect();
        if let Some(s) = self.session_mut() {
            s.add_files(&files);
        }
        if a.commands.is_empty() {
            self.refresh_view();
        } else if self.carry_out_now_asking(&a.label, a.commands) && !placed.is_empty() {
            self.ed.selected = placed.into_iter().collect();
        }
        if let Some(r) = a.refused {
            self.tell(r);
        }
        if let Some(w) = a.wishes.into_iter().next() {
            self.ask_connection(w);
        }
    }

    /// Makes the elements anew from the model.
    fn refresh_view(&mut self) {
        let Some(d) = self.diagram() else { return self.sync_nothing() };
        let Some(s) = self.session() else { return };
        let look = self.architecture.filters.overlay.clone();
        let scene = view::project_as(s.model(), &d, &s.project().files, &look);
        let state = s.state();
        self.ed.replace(scene.clone());
        let v = self.arch.as_mut().expect("has a diagram");
        // it's what the editor has now, which it may have completed
        v.shown = Scene { elements: self.ed.elements().to_vec(), ..scene };
        v.state = Some(state);
    }

    /// Whether a project is in front, but none of its diagrams.
    pub(crate) fn has_nowhere_to_draw(&self) -> bool {
        self.arch.is_some() && self.diagram().is_none()
    }

    pub(crate) fn tell_nowhere(&mut self) {
        self.tell(t("arch.nowhere", "Open a diagram first, or make one"));
    }

    /// What's wrong with what an AI app did to the elements, if the project can't keep all of it.
    pub(crate) fn cant_keep(&self) -> Option<String> {
        let v = self.arch.as_ref()?;
        let (Some(s), Some(d)) = (self.session(), self.diagram()) else {
            return Some("No diagram of the architecture project is open".into());
        };
        let a = view::absorb(s.model(), &d, &v.shown, &self.ed.scene);
        if !a.wishes.is_empty() {
            return Some("Lines between objects of the architecture model are connections, which only the user can make".into());
        }
        if self.only_proposals() && *s.showing() == crate::architecture::Showing::Current {
            return Some("This landscape is only changed by proposals. The user can make one, and then this works on it".into());
        }
        if s.is_read_only() {
            return Some("A version is shown, which can only be looked at (read-only)".into());
        }
        if !self.prefs.architecture_ai.changes && !crate::architecture::tools::only_draws(&a.commands) {
            return Some(crate::model_tools::NOT_ALLOWED.into());
        }
        let wrong = || crate::architecture::would(s.model(), &a.commands, crate::model::now_ms()).err().map(|e| e.message);
        let harm = || (!self.harm_of(&a.commands).is_empty()).then(|| "Steps of flows are about this, so only the user can change it".to_string());
        a.refused.or_else(wrong).or_else(harm).map(|e| e.trim_end_matches('.').into())
    }

    /// Has what isn't of the project in front be only drawn.
    pub(crate) fn loosen(&self, scene: &mut Scene) {
        let m = self.session().map(Session::model);
        loosen(scene, |p| match (p, m) {
            (Part::Node { object, .. }, Some(m)) => m.objects.contains_key(object),
            (Part::Edge { connection, .. }, Some(m)) => m.connections.contains_key(connection),
            _ => false,
        });
    }

    fn sync_nothing(&mut self) {
        self.ed.replace(Scene::default());
        if let Some(v) = &mut self.arch {
            (v.diagram, v.shown, v.state) = (None, Scene::default(), None);
        }
    }

    /// While an object is moved or sized, what's on it goes along.
    pub(crate) fn dress_moving(&mut self) {
        let Some(v) = &self.arch else { return };
        if self.canvas.editing.is_some() || !self.canvas.busy() || same_elements(self.ed.elements(), &v.shown.elements) {
            return;
        }
        let Some(s) = self.session() else { return };
        let mut all = self.ed.elements().to_vec();
        if let Some(d) = self.diagram() {
            view::fit_frames(s.model(), &d, &mut all);
        }
        self.ed.scene.elements = view::dress(s.model(), &self.ed.scene.files, &all);
    }

    pub fn can_undo(&self) -> bool {
        self.session().map_or_else(|| self.ed.can_undo(), |s| s.can_undo().is_some())
    }

    pub fn can_redo(&self) -> bool {
        self.session().map_or_else(|| self.ed.can_redo(), |s| s.can_redo().is_some())
    }

    /// Takes the last step in the project back, or does it again, whatever diagram it was on.
    pub(crate) fn step_project(&mut self, back: bool) {
        self.sync();
        let Some(s) = self.session_mut() else { return };
        let label = if back { s.can_undo() } else { s.can_redo() }.map(String::from);
        let on = if back { s.undo() } else { s.redo() };
        if let Some(why) = s.last_problem.take() {
            self.refresh_view();
            return self.tell(visual(&why));
        }
        let (Some(label), Some(on)) = (label, on) else { return };
        let name = on.as_ref().and_then(|d| Some(s.model().diagrams.get(d)?.name.clone()));
        let here = self.arch.as_ref().and_then(|v| v.diagram.clone());
        self.refresh_view();
        if let Some(name) = name.filter(|_| on != here) {
            let values = [("what", &*label), ("diagram", &*name)];
            let text = if back {
                fill("arch.undone_on", "Undone: {what} (on “{diagram}”)", &values)
            } else {
                fill("arch.redone_on", "Done again: {what} (on “{diagram}”)", &values)
            };
            self.tell(text);
        }
    }

    // ------------------------------------------------------- what's selected

    /// The only object or connection that's selected.
    pub fn selected_part(&self) -> Option<Part> {
        self.arch.as_ref()?;
        match &self.ed.selection()[..] {
            [e] => view::part(e).filter(|p| *p != Part::Other),
            _ => None,
        }
    }

    /// All objects and connections that are selected.
    pub fn selected_parts(&self) -> (Vec<Id>, Vec<Id>) {
        let (mut objects, mut connections) = (vec![], vec![]);
        if self.arch.is_some() {
            for e in self.ed.elements().iter().filter(|e| self.ed.selected.contains(&e.id)) {
                match view::part(e) {
                    Some(Part::Node { object, .. }) => objects.push(object),
                    Some(Part::Edge { connection, .. }) => connections.push(connection),
                    _ => {}
                }
            }
        }
        (objects, connections)
    }

    pub(crate) fn part_of_element(&self, id: &str) -> Option<Part> {
        self.arch.as_ref()?;
        view::part(self.ed.get(id)?)
    }

    pub fn selected_object(&self) -> Option<Arc<Object>> {
        match self.selected_part()? {
            Part::Node { object, .. } => self.session()?.model().objects.get(&object).cloned(),
            _ => None,
        }
    }

    /// Whether the selected object can have something inside.
    pub(crate) fn goes_somewhere(&self) -> bool {
        self.selected_object().is_some_and(|o| self.session().is_some_and(|s| s.model().meant(&o).kind.level_inside().is_some()))
    }

    fn ask_connection(&mut self, w: Wish) {
        if self.view {
            return;
        }
        self.architecture.chooser = self.chooser_for(w);
    }

    /// Puts an object that's in the model on the diagram, or shows where it is.
    pub fn place_object(&mut self, id: &str, at: Pt) {
        self.settle();
        let (Some(s), Some(d)) = (self.session(), self.diagram()) else { return };
        if let Some(p) = d.placements.values().find(|p| p.object == id) {
            let place = p.id.clone();
            return self.point_out(&place);
        }
        let Some(o) = s.model().objects.get(id).cloned() else { return };
        let (p, label) = (choose::placement(&d, &o, at), format!("Add {}", o.name));
        let new = p.id.clone();
        if self.carry_out_now(&label, vec![Command::Place { diagram: d.id.clone(), placement: p }]) {
            self.ed.selected = [new].into();
        }
    }

    /// Shows an object or a connection where it's drawn: on this diagram if it's there, or on one that's asked for, or
    /// else on the first that has it. Tells whether there is one.
    pub fn show_where(&mut self, kind: crate::architecture::Kind, id: &str, on: Option<&str>) -> bool {
        use crate::architecture::Kind;
        self.settle();
        let Some(s) = self.session() else { return false };
        let all = if kind == Kind::Object { s.graph().shown_in(id) } else { s.graph().drawn_in(id) };
        let here = self.arch.as_ref().and_then(|v| v.diagram.as_ref()).filter(|d| all.contains(d)).cloned();
        let Some(to) = on.map(Id::from).or(here).or_else(|| all.first().cloned()) else { return false };
        self.show_diagram(&to);
        let Some(d) = self.diagram() else { return false };
        let found = match kind {
            Kind::Object => d.placements.values().find(|p| p.object == id).map(|p| p.id.clone()),
            _ => d.edges.values().find(|e| e.connection == id).map(|e| e.id.clone()),
        };
        if let Some(e) = &found {
            self.point_out(e);
        }
        found.is_some()
    }

    /// Selects something on the diagram and has it be in view.
    pub fn point_out(&mut self, element: &str) {
        self.tool = crate::app::Tool::Select;
        self.look_after_filters();
        if self.is_veiled(element) {
            return self.tell(t("arch.filters_hide_it", "It's here, but the filters hide it"));
        }
        self.ed.selected = [element.to_string()].into();
        if let Some(b) = self.ed.bounds_of(&self.ed.selected).filter(|b| !self.canvas.shows(b)) {
            self.canvas.reveal(b);
        }
    }
}

/// Where a project starts: with the first context diagram of the domain that's shown first.
fn first_diagram(m: &Model) -> Option<Id> {
    let g = crate::architecture::Graph::new(m);
    let first = m.landscape.default_domain.as_ref().and_then(|d| m.domains.get(d));
    let root = first.and_then(|d| g.diagrams(&d.root).first().cloned());
    root.or_else(|| m.diagrams.values().min_by_key(|d| d.level.depth()).map(|d| d.id.clone()))
}

/// How the names of the files end.
pub const ENDING: &str = "excalipanel";

/// Whether a text is a project rather than a drawing, whatever its file is called.
/// What a file for an import looks like, as a JSON schema.
pub fn import_schema() -> &'static str {
    import::SCHEMA
}

pub fn is_project(text: &str) -> bool {
    #[derive(serde::Deserialize)]
    struct Head {
        #[serde(rename = "type", default)]
        kind: serde_json::Value,
    }
    serde_json::from_str::<Head>(text).is_ok_and(|h| h.kind == crate::architecture::TYPE)
}

/// Whether a text is a model to import, in the format for other programs.
pub fn is_model(path: &Path, text: &str) -> bool {
    let yaml = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("yaml") || e.eq_ignore_ascii_case("yml"));
    #[derive(serde::Deserialize)]
    struct Head {
        #[serde(default)]
        format: serde_json::Value,
        /// IcePanel's have this.
        #[serde(default, rename = "modelObjects")]
        model_objects: serde_json::Value,
    }
    let ours = |h: Head| h.format == crate::architecture::FORMAT || !h.model_objects.is_null();
    yaml || crate::architecture::is_c4(text) || serde_json::from_str::<Head>(text).is_ok_and(ours)
}

/// What's copied from a diagram is only drawn elsewhere: its objects can be changed like any shapes, and stay together.
/// Those to `keep` stay what they are.
pub(crate) fn loosen(scene: &mut Scene, keep: impl Fn(&Part) -> bool) {
    let kept: Ids = scene.elements.iter().filter(|e| view::part(e).is_some_and(|p| keep(&p))).map(|e| e.id.clone()).collect();
    let group: HashMap<String, String> = scene
        .elements
        .iter()
        .filter(|e| matches!(view::part(e), Some(Part::Node { .. })))
        .map(|e| (e.id.clone(), crate::model::new_id()))
        .collect();
    for e in &mut scene.elements {
        if e.custom(view::KEY).is_none() || view::part(e).is_none() {
            continue;
        }
        let of = e.part_of().map(String::from).or_else(|| e.container_id.clone()).unwrap_or_else(|| e.id.clone());
        if kept.contains(&of) {
            continue;
        }
        let detail = e.part_of().is_some();
        let e: &mut Element = Arc::make_mut(e);
        if let Some(g) = group.get(&of) {
            e.group_ids.insert(0, g.clone());
        }
        if detail {
            e.locked = false;
        }
        e.forget_custom(view::KEY);
    }
}
