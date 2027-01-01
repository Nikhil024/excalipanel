//! Where things are in the code: the repositories of a landscape with their folders on this computer, what's in these against what's in
//! the model, and the places that objects have. Folders are only looked through when somebody asks for it, and in the background.

use super::inspector::{Picked, head, pick, search_pick};
use super::objects::{all_or, count_line, listed, looker, nothing_here, square};
use super::table::{Col, Table, cell, ground};
use super::{Page, fields, kind_icon, kind_word};
use crate::app::{App, Ask};
use crate::architecture::code::{Against, By, New, Place, State, Tree, address_of, against, is_code_link, repository_address, taken, tidy, typed, unknown_repositories, without_repository};
use crate::architecture::rules::{Outcome, Rule, Source, check_code};
use crate::architecture::{Command, Graph, Id, Kind, Model, ObjectKind, Status, links, plain_name};
use crate::folder;
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::model::{new_id, now_ms};
use crate::ui::{accent, bad, danger_item, first_button, icon_button, item, wrapped};
use egui::{Pos2, RichText, Sense, Stroke, Ui, pos2, vec2};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::Duration;

/// Two braces with a line between.
pub(super) const CODE: &str = "M7 4 C5 4 5 5 5 7 C5 9 4.5 10 3 10 C4.5 10 5 11 5 13 C5 15 5 16 7 16 M13 4 C15 4 15 5 15 7 C15 9 15.5 10 17 10 C15.5 10 15 11 15 13 C15 15 15 16 13 16";

/// What's listed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Part {
    #[default]
    Missing,
    New,
    Links,
    Found,
}

/// A link that was asked for on the web, and what came of that.
#[derive(Clone, Debug, PartialEq)]
pub enum Answer {
    There,
    /// There's nothing, or only for whoever is signed in.
    Gone,
    /// Nobody could tell, with why.
    Unclear(String),
}

/// What a look through the folders came to.
struct Looked {
    /// By the repository: its files, or why there are none.
    trees: BTreeMap<Id, Result<Arc<Tree>, String>>,
    /// What the rules about code came to, and for which of them that is.
    rules: Outcome,
    of: BTreeMap<Id, Rule>,
    /// Local files that links lead to and that aren't there.
    dead: BTreeSet<(Id, Id)>,
}

struct Looking {
    project: Id,
    answer: Receiver<Looked>,
    stop: Arc<AtomicBool>,
}

/// The words and the place of a repository that's typed in.
struct Typing {
    id: Option<Id>,
    name: String,
    url: String,
    branch: String,
    fresh: bool,
}

/// A place that's typed in for an object.
struct Placing {
    object: Id,
    /// Which of its places it takes the place of.
    instead: Option<usize>,
    repository: Id,
    text: String,
    fresh: bool,
}

#[derive(Default)]
pub struct CodePage {
    pub part: Part,
    pub search: String,
    pub table: Table,
    /// Whether those that were left out are listed too.
    with_passed: bool,
    looking: Option<Looking>,
    looked: Option<(Id, Looked)>,
    made: Option<(Arc<Graph>, Id, Arc<Against>)>,
    /// Goes up with each look that ended, and with each answer of the web.
    pub(super) looks: usize,
    lines: Option<(Shown, Arc<Lines>)>,
    linked: Option<(Arc<Graph>, Arc<Linked>)>,
    /// What new things are to be in, where somebody chose that.
    parents: BTreeMap<String, Id>,
    reason: String,
    typing: Option<Typing>,
    placing: Option<Placing>,
    /// The repository that a folder is chosen for.
    choosing: Option<Id>,
    asked: Option<Receiver<Vec<(String, Answer)>>>,
    pub answers: BTreeMap<String, Answer>,
}

/// A row of the table.
#[derive(Clone)]
struct Line {
    key: Id,
    icon: &'static str,
    name: String,
    /// What became of it.
    what: String,
    at: String,
    bad: bool,
}

/// What the rows are for: the state of the model, the part, what's searched for, whether what was left out is there, and the look.
type Shown = (Arc<Graph>, Part, String, bool, usize);

/// The rows of the table, and how many links lead nowhere, which is said whatever part is seen.
struct Lines {
    rows: Vec<Line>,
    dead: usize,
}

/// What all links of the model say, which is a lot to read anew for each frame.
struct Linked {
    /// Repositories that they lead to and that aren't in the list, with how many do.
    unknown: Vec<(String, usize)>,
    /// Pages on the web.
    pages: BTreeSet<String>,
}

/// How much of the model is in the code, as people say it.
fn number_text(n: Option<u32>) -> String {
    n.map_or_else(|| "–".into(), |n| format!("{n}"))
}

/// Local files that links lead to and that aren't there.
fn dead_files(m: &Model, project: Option<&Path>, roots: &BTreeMap<Id, PathBuf>) -> BTreeSet<(Id, Id)> {
    let mut out = BTreeSet::new();
    let all = m.objects.values().map(|o| (&o.id, &o.links)).chain(m.connections.values().map(|c| (&c.id, &c.links))).chain(m.decisions.values().map(|d| (&d.id, &d.links)));
    for (of, l) in all.flat_map(|(of, l)| l.iter().map(move |l| (of, l))) {
        if let links::Target::File(p) = links::target(&l.url)
            // looking for a file on another computer signs in there, and who wrote the link would be told
            && !p.starts_with("//") && !p.starts_with(r"\\")
            // the line behind the name of a file isn't a part of it
            && let Some(full) = links::full_path(p.rsplit_once(':').filter(|x| x.0.len() > 1 && x.1.bytes().all(|b| b.is_ascii_digit())).map_or(p.as_str(), |x| x.0), project)
            && !full.exists()
            // some are written as from the top of a repository on
            && !roots.values().any(|r| tidy(&p).is_some_and(|p| p != full.to_string_lossy() && r.join(p.rsplit_once(':').map_or(p.as_str(), |x| x.0)).exists()))
        {
            out.insert((of.clone(), l.id.clone()));
        }
    }
    out
}

impl App {
    /// The folders that were chosen on this computer for the repositories of the project in front. They're never in the project.
    pub fn code_folders(&self) -> BTreeMap<Id, String> {
        self.usage().folders
    }

    pub fn set_code_folder(&mut self, repository: &str, folder: Option<&Path>) {
        let Some(id) = self.session().map(|s| s.project().id.clone()) else { return };
        let r = repository.to_string();
        self.with_usage_of(id, |u| match folder {
            Some(f) => drop(u.folders.insert(r, f.to_string_lossy().into_owned())),
            None => drop(u.folders.remove(&r)),
        });
        self.architecture.code.made = None;
    }

    /// Goes on with a folder that was chosen. Without a repository that it's for, it's that where it comes from, or a new one.
    pub(crate) fn code_folder_chosen(&mut self, path: &Path) {
        // the app's own window has no way to choose a folder, so there it's the one that the file is in
        let folder = if path.is_dir() { path.to_path_buf() } else { folder::top_of(path) };
        let own = folder::origin(&folder);
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        let known = self.architecture.code.choosing.take().filter(|r| m.landscape.code.repositories.contains_key(r));
        let known = known.or_else(|| own.url.as_ref().and_then(|u| crate::architecture::code::repository_named(&m, u)));
        let id = match known {
            Some(id) => id,
            None => {
                let id = new_id();
                let name = own.url.as_ref().and_then(|u| u.rsplit('/').next()).map_or_else(|| crate::app::file_name(&folder), String::from);
                let branch = own.branch.clone().filter(|b| b != "main" && matches!(b.as_str(), "master" | "develop" | "trunk")).unwrap_or_default();
                let mut r = json!({ "name": name });
                if let Some(u) = own.url { r["url"] = json!(u) }
                if !branch.is_empty() { r["branch"] = json!(branch) }
                if !self.patch_landscape(&format!("Add the repository {name}"), json!({ "code": { "repositories": { id.clone(): r } } })) {
                    return;
                }
                id
            }
        };
        self.set_code_folder(&id, Some(&folder));
        self.turn_to(Page::Code);
        self.look_at_code();
    }

    pub(super) fn patch_landscape(&mut self, label: &str, v: serde_json::Value) -> bool {
        let Some(id) = self.session().map(|s| s.model().landscape.id.clone()) else { return false };
        self.carry_out(label, vec![Command::Patch { kind: Kind::Landscape, id, fields: fields(v) }])
    }

    /// Looks through all folders that were chosen, in the background.
    pub fn look_at_code(&mut self) {
        let folders = self.code_folders();
        let Some((project, m, path)) = self.session().map(|s| (s.project().id.clone(), s.model().clone(), s.path.clone())) else { return };
        if let Some(l) = self.architecture.code.looking.take() {
            l.stop.store(true, Ordering::Relaxed);
        }
        let stop = Arc::new(AtomicBool::new(false));
        let (send, answer) = channel();
        self.architecture.code.looking = Some(Looking { project, answer, stop: stop.clone() });
        let work = move || {
            let roots: BTreeMap<Id, PathBuf> = folders.into_iter().filter(|(r, _)| m.landscape.code.repositories.contains_key(r)).map(|(r, f)| (r, PathBuf::from(f))).collect();
            let trees: BTreeMap<Id, Result<Arc<Tree>, String>> = roots.iter().map(|(r, f)| (r.clone(), folder::look(f, &stop).map(Arc::new))).collect();
            let sources: Vec<Source> = trees.iter().filter_map(|(r, t)| Some(Source { repository: r.clone(), tree: t.as_ref().ok()?.clone(), only: None })).collect();
            let read = |r: &Id, f: &str| roots.get(r).map_or(Err("can't be read"), |root| folder::text(root, f));
            let rules = check_code(&m, &sources, &read, &stop);
            let _ = send.send(Looked { trees, rules, of: m.landscape.rules.clone(), dead: dead_files(&m, path.as_deref(), &roots) });
        };
        if cfg!(target_arch = "wasm32") { work() } else { drop(std::thread::spawn(work)) }
    }

    /// Whether folders are being looked through. Takes what came of it once that's there.
    pub fn hears_of_code(&mut self, ctx: &egui::Context) -> bool {
        let c = &mut self.architecture.code;
        if let Some(r) = &c.asked {
            match r.try_recv() {
                Ok(l) => {
                    c.answers.extend(l);
                    c.asked = None;
                    c.looks += 1;
                }
                Err(TryRecvError::Disconnected) => c.asked = None,
                Err(TryRecvError::Empty) => ctx.request_repaint_after(Duration::from_millis(150)),
            }
        }
        let Some(l) = &c.looking else { return false };
        match l.answer.try_recv() {
            Ok(x) => {
                c.looked = Some((l.project.clone(), x));
                (c.looking, c.made) = (None, None);
                c.looks += 1;
                false
            }
            Err(TryRecvError::Disconnected) => {
                c.looking = None;
                false
            }
            Err(TryRecvError::Empty) => {
                ctx.request_repaint_after(Duration::from_millis(80));
                true
            }
        }
    }

    fn looked(&self) -> Option<&Looked> {
        let id = &self.session()?.project().id;
        self.architecture.code.looked.as_ref().filter(|l| l.0 == *id).map(|l| &l.1)
    }

    /// What of the model is in the folders that were looked through, worked out once for each change.
    pub fn code_against(&mut self) -> Option<Arc<Against>> {
        let (g, project) = self.session().map(|s| (s.graph().clone(), s.project().id.clone()))?;
        if let Some((of, p, a)) = &self.architecture.code.made
            && Arc::ptr_eq(of, &g) && *p == project
        {
            return Some(a.clone());
        }
        let trees: BTreeMap<Id, Arc<Tree>> = self.looked()?.trees.iter().filter_map(|(r, t)| Some((r.clone(), t.as_ref().ok()?.clone()))).collect();
        let a = Arc::new(against(self.session()?.model(), &trees));
        self.architecture.code.made = Some((g, project, a.clone()));
        Some(a)
    }

    /// What rules about code came to, as far as they're still as they were then.
    pub(super) fn code_outcome(&self) -> Option<Outcome> {
        let (l, m) = (self.looked()?, self.session()?.model());
        if l.rules.states.is_empty() {
            return None;
        }
        let same = |r: &Id| l.of.get(r).is_some_and(|x| m.landscape.rules.get(r).is_some_and(|y| (&x.check, &x.except, x.off, x.severity) == (&y.check, &y.except, y.off, y.severity)));
        let mut o = l.rules.clone();
        o.breaches.retain(|b| same(&b.rule));
        o.states.retain(|r, _| same(r));
        Some(o)
    }

    // ------------------------------------------------------------------------------ the page

    pub(super) fn code_page(&mut self, ui: &mut Ui) {
        let busy = self.hears_of_code(ui.ctx());
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        self.repositories(ui, &m, busy);
        ui.add_space(6.0);
        if m.landscape.code.repositories.is_empty() && self.architecture.code.typing.is_none() {
            return;
        }
        let Some(a) = self.code_against() else {
            if !busy {
                ui.add_space(24.0);
                ui.vertical_centered(|ui| {
                    ui.set_max_width(560.0);
                    let text = if crate::IN_A_PAGE {
                        t("arch.code_in_a_page", "A page in a browser gets at no folders, so the code can only be held against the model in the app for the desktop or at the command line. What was found there is above.")
                    } else {
                        t("arch.code_not_looked", "Choose the folder of a repository, and see what of the model is in there, what isn't, and what the model doesn't have. Only the names and places of files are looked at, and only here.")
                    };
                    ui.label(RichText::new(text).weak());
                });
            }
            return;
        };
        self.code_number(ui, &a, &m);
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
            let missing = a.rows.iter().filter(|r| matches!(r.state, State::Gone | State::Unknown)).count();
            let found = a.rows.iter().filter(|r| matches!(r.state, State::Found(_))).count();
            let links = self.code_rows(&a).dead;
            let parts = [
                (Part::Missing, t("arch.code_missing", "Not found"), missing), (Part::New, t("arch.code_new", "Not in the model"), a.new.len()), (Part::Links, t("arch.code_links", "Links to nowhere"), links),
                (Part::Found, t("arch.code_found", "Found"), found),
            ];
            for (p, name, n) in parts {
                let on = self.architecture.code.part == p;
                let b = ui.selectable_label(on, format!("{name}  {n}"));
                b.widget_info(|| egui::WidgetInfo::selected(egui::Role::Tab, true, on, format!("{name}, {n}")));
                if b.clicked() && !on {
                    self.architecture.code.part = p;
                    self.architecture.code.table = Table::default();
                }
            }
            looker(ui, &mut self.architecture.code.search, t("arch.search_code", "Search here..."));
            if self.architecture.code.part == Part::New && !a.passed.is_empty() {
                let label = fill("arch.with_passed", "Also those left out ({n})", &[("n", &a.passed.len().to_string())]);
                ui.checkbox(&mut self.architecture.code.with_passed, label);
            }
        });
        if a.cut {
            ui.label(RichText::new(t("arch.code_cut", "There's more in a folder than what's looked at, so something may only seem to be missing.")).size(12.0).weak());
        }
        ui.add_space(4.0);
        self.split(ui, |app, ui| app.code_table(ui, &a), |app, ui| app.code_pane(ui, &a));
    }

    /// The repositories, each with its folder here.
    fn repositories(&mut self, ui: &mut Ui, m: &Model, busy: bool) {
        let all = &m.landscape.code.repositories;
        let folders = self.code_folders();
        let edit = !self.view;
        if all.is_empty() && self.architecture.code.typing.is_none() {
            ui.add_space(30.0);
            ui.vertical_centered(|ui| {
                ui.set_max_width(560.0);
                ui.label(RichText::new(t("arch.no_repositories", "Where's the code?")).size(17.0));
                let about = t("arch.no_repositories_about", "Say which repositories this landscape is in. Then objects can say where they are in there, a file leads to whoever knows about it, and the model can be held against the code.");
                ui.label(RichText::new(about).weak());
            });
        }
        for (id, r) in all {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let (at, _) = ui.allocate_exact_size(vec2(18.0, 22.0), Sense::hover());
                icons::paint(ui.painter(), at.shrink2(vec2(1.0, 3.0)), CODE, ui.visuals().text_color(), 1.3);
                ui.label(RichText::new(visual(&r.name)).strong());
                if !r.url.is_empty() {
                    ui.label(RichText::new(visual(r.url.trim_start_matches("https://"))).size(12.0).weak());
                }
                let problem = self.looked().and_then(|l| l.trees.get(id)).and_then(|t| t.as_ref().err().cloned());
                if !crate::IN_A_PAGE {
                    match folders.get(id) {
                        Some(f) => {
                            let short = crate::app::file_name(Path::new(f));
                            let b = ui.button(format!("{} {}", t("arch.folder", "Folder:"), visual(&short))).on_hover_text(visual(f));
                            if b.clicked() {
                                self.architecture.code.choosing = Some(id.clone());
                                self.ask = Some(Ask::CodeFolder);
                            }
                            if icon_button(ui, icons::CLOSE, &fill("arch.forget_folder", "Forget the folder of {name}", &[("name", &r.name)]), false, true, 22.0, "").clicked() {
                                self.set_code_folder(id, None);
                                self.architecture.code.looked = None;
                                self.architecture.code.looks += 1;
                            }
                        }
                        None => {
                            if ui.button(t("arch.choose_code_folder", "Choose its folder…")).on_hover_text(t("arch.folder_stays", "Which folder it is stays on this computer, and isn't in the project")).clicked() {
                                self.architecture.code.choosing = Some(id.clone());
                                self.ask = Some(Ask::CodeFolder);
                            }
                        }
                    }
                }
                if let Some(p) = problem {
                    ui.label(RichText::new(visual(&p)).size(12.0).color(bad(ui)));
                }
                if edit {
                    let b = icon_button(ui, icons::MORE, &fill("arch.change_repository", "Change {name}", &[("name", &r.name)]), false, true, 22.0, "");
                    egui::Popup::menu(&b).show(|ui| {
                        ui.set_width(180.0);
                        if item(ui, t("arch.edit_repository", "Name and address…"), "") {
                            self.architecture.code.typing = Some(Typing { id: Some(id.clone()), name: r.name.clone(), url: r.url.clone(), branch: r.branch.clone(), fresh: true });
                        }
                        if danger_item(ui, t("arch.delete_repository", "Delete")) {
                            let c = without_repository(m, id);
                            self.carry_out(&format!("Delete the repository {}", r.name), c);
                        }
                    });
                }
            });
        }
        self.repository_typed(ui, m);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            if !crate::IN_A_PAGE && !folders.is_empty() {
                if busy {
                    ui.spinner();
                    ui.label(RichText::new(t("arch.looking_at_code", "Looking through the folders…")).weak());
                    if ui.button(t("arch.stop_looking", "Stop")).clicked()
                        && let Some(l) = self.architecture.code.looking.take()
                    {
                        l.stop.store(true, Ordering::Relaxed);
                    }
                } else if first_button(ui, if self.looked().is_some() { t("arch.look_code_again", "Look again") } else { t("arch.look_at_code", "Look at the code") }, vec2(130.0, 26.0)).clicked() {
                    self.look_at_code();
                }
            }
            if edit && self.architecture.code.typing.is_none() {
                if !crate::IN_A_PAGE && ui.button(t("arch.add_folder", "Add a folder…")).on_hover_text(t("arch.add_folder_about", "The repository is told by what's in the folder")).clicked() {
                    self.architecture.code.choosing = None;
                    self.ask = Some(Ask::CodeFolder);
                }
                if ui.button(t("arch.add_repository", "Add a repository…")).clicked() {
                    self.architecture.code.typing = Some(Typing { id: None, name: String::new(), url: String::new(), branch: String::new(), fresh: true });
                }
                for (u, n) in self.code_linked(m).unknown.iter().take(2) {
                    let name = u.rsplit('/').next().unwrap_or_default().to_string();
                    let label = fill("arch.add_linked", "Add {name}, where {n} links lead", &[("name", &name), ("n", &n.to_string())]);
                    if ui.button(RichText::new(label).size(12.5)).on_hover_text(visual(u)).clicked() {
                        self.patch_landscape(&format!("Add the repository {name}"), json!({ "code": { "repositories": { new_id(): { "name": name, "url": u } } } }));
                    }
                }
            }
        });
    }

    fn repository_typed(&mut self, ui: &mut Ui, m: &Model) {
        let Some(mut x) = self.architecture.code.typing.take() else { return };
        let (mut keep, mut save) = (true, false);
        egui::Frame::new().fill(ui.visuals().widgets.inactive.bg_fill).corner_radius(8).inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                let field = |ui: &mut Ui, label: &str, text: &mut String, width: f32, hint: &str| {
                    ui.label(RichText::new(label).size(12.5));
                    let e = ui.add(egui::TextEdit::singleline(text).desired_width(width).hint_text(hint).char_limit(400));
                    e.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, label));
                    e
                };
                let first = field(ui, t("arch.name", "Name"), &mut x.name, 130.0, "");
                if std::mem::take(&mut x.fresh) {
                    first.request_focus();
                }
                field(ui, t("arch.web_address", "Address on the web"), &mut x.url, 260.0, "https://github.com/example/shop");
                field(ui, t("arch.main_branch", "Main branch"), &mut x.branch, 80.0, "main");
                let fine = x.url.trim().is_empty() || repository_address(&x.url).is_some();
                let twice = m.landscape.code.repositories.iter().any(|(i, r)| Some(i) != x.id.as_ref() && plain_name(&r.name) == plain_name(&x.name));
                let ready = !x.name.trim().is_empty() && fine && !twice;
                save = ui.add_enabled(ready, egui::Button::new(t("arch.save", "Save"))).clicked() || ready && ui.input(|i| i.key_pressed(egui::Key::Enter));
                keep = !ui.button(t("buttons.cancel", "Cancel")).clicked() && !ui.input(|i| i.key_pressed(egui::Key::Escape));
                if !fine {
                    ui.label(RichText::new(t("arch.bad_repository", "This isn't the address of a repository")).size(12.0).color(bad(ui)));
                } else if twice {
                    ui.label(RichText::new(t("arch.repository_twice", "There's one with this name already")).size(12.0).color(bad(ui)));
                }
            });
        });
        if save {
            let some = |s: &str| if s.trim().is_empty() { json!(null) } else { json!(s.trim()) };
            let id = x.id.clone().unwrap_or_else(new_id);
            let v = json!({ "name": x.name.trim(), "url": some(&x.url), "branch": some(&x.branch) });
            if self.patch_landscape(&format!("Set the repository {}", x.name.trim()), json!({ "code": { "repositories": { id: v } } })) {
                return;
            }
        }
        if keep {
            self.architecture.code.typing = Some(x);
        }
    }

    /// The number with what it's of, and how it was before.
    fn code_number(&mut self, ui: &mut Ui, a: &Against, m: &Model) {
        let n = a.number();
        let days = &m.landscape.code.days;
        let today = chrono::Local::now().format("%Y-%m-%d").to_string();
        let kept = days.get(&today).is_some_and(|d| (d.found as usize, d.counted as usize) == (a.found, a.counted));
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            let color = match n {
                Some(80..) => super::knowledge::shade("#2f9e44", self.prefs.dark),
                Some(50..) => super::knowledge::shade("#e8590c", self.prefs.dark),
                Some(_) => super::knowledge::shade("#e03131", self.prefs.dark),
                None => ui.visuals().weak_text_color(),
            };
            let (r, resp) = ui.allocate_exact_size(vec2(84.0, 44.0), Sense::hover());
            let g = ui.painter().layout_no_wrap(number_text(n), egui::FontId::proportional(36.0), color);
            let w = g.size().x;
            ui.painter().galley(pos2(r.left(), r.center().y - g.size().y / 2.0), g, color);
            ui.painter().text(pos2(r.left() + w + 4.0, r.center().y + 9.0), egui::Align2::LEFT_CENTER, "/100", egui::FontId::proportional(12.0), ui.visuals().weak_text_color());
            let label = fill("arch.code_number", "{n} of 100 of the model is in the code", &[("n", &number_text(n))]);
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &label));
            ui.vertical(|ui| {
                ui.set_width(330.0);
                let v = [("found", a.found.to_string()), ("counted", a.counted.to_string())];
                let v: Vec<(&str, &str)> = v.iter().map(|(a, b)| (*a, b.as_str())).collect();
                ui.label(RichText::new(fill("arch.code_counts", "{found} of {counted} were found", &v)).strong());
                let not = a.rows.iter().filter(|r| r.state == State::NotLooked).count();
                let about = if not > 0 {
                    fill("arch.code_not_counted", "Not counted: {n} in repositories without a folder here, people, and what's external or only planned", &[("n", &not.to_string())])
                } else {
                    t("arch.code_counted", "Systems, apps, components, code, and stores that say where they are. Not people, nor what's external or only planned").into()
                };
                wrapped(ui, &about, |t| t.size(12.0).weak());
            });
            if days.len() > 1 {
                self.trend(ui, m);
            }
            if !self.view && n.is_some() && !kept {
                let b = ui.button(t("arch.keep_number", "Keep today's number")).on_hover_text(t("arch.keep_number_about", "It's kept in the project, one for each day, to see how it goes"));
                if b.clicked() {
                    let mut all = json!({ today.clone(): { "found": a.found, "counted": a.counted } });
                    // only so many days, the last ones
                    for d in days.keys().filter(|d| **d != today).take((days.len() + 1).saturating_sub(crate::architecture::code::MOST_DAYS)) {
                        all[d] = json!(null);
                    }
                    self.patch_landscape("Keep how much of the model is in the code", json!({ "code": { "days": all } }));
                }
            }
        });
    }

    /// The numbers of the days that were kept, as a line.
    fn trend(&self, ui: &mut Ui, m: &Model) {
        let day = |s: &str| chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").ok().map(|d| chrono::Datelike::num_days_from_ce(&d));
        let all: Vec<(i32, u32, &String)> = m.landscape.code.days.iter().filter_map(|(d, x)| Some((day(d)?, x.number()?, d))).collect();
        let (Some(first), Some(last)) = (all.first(), all.last()) else { return };
        let (r, resp) = ui.allocate_exact_size(vec2(220.0, 44.0), Sense::hover());
        let v = ui.visuals();
        let plot = r.shrink2(vec2(6.0, 6.0)).with_max_x(r.right() - 30.0);
        let wide = (last.0 - first.0).max(1) as f32;
        let at = |d: i32, n: u32| -> Pos2 { pos2(plot.left() + plot.width() * (d - first.0) as f32 / wide, plot.bottom() - plot.height() * n as f32 / 100.0) };
        for n in [0u32, 100] {
            ui.painter().hline(plot.x_range(), at(first.0, n).y, Stroke::new(1.0, v.weak_text_color().gamma_multiply(0.35)));
        }
        let ink = accent(v.dark_mode);
        let line: Vec<Pos2> = all.iter().map(|(d, n, _)| at(*d, *n)).collect();
        ui.painter().add(egui::Shape::line(line.clone(), Stroke::new(2.0, ink)));
        if let Some(p) = line.last() {
            ui.painter().circle_filled(*p, 3.0, ink);
            ui.painter().text(pos2(plot.right() + 7.0, p.y), egui::Align2::LEFT_CENTER, last.1.to_string(), egui::FontId::proportional(12.0), v.text_color());
        }
        let told = fill("arch.trend", "How much of the model was in the code: {from} on {first}, {to} on {last}", &[("from", &first.1.to_string()), ("first", first.2), ("to", &last.1.to_string()), ("last", last.2)]);
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, &told));
        resp.on_hover_ui(|ui| {
            for (_, n, d) in all.iter().rev().take(12) {
                ui.label(format!("{d}  {n}"));
            }
        });
    }

    /// Places and links that lead nowhere: those of the code, files on this computer, and what the web said.
    fn dead_links(&self, m: &Model, a: &Against) -> Vec<Line> {
        let mut out = vec![];
        let icon = |id: &Id| m.objects.get(id).map_or(Page::Connections.icon(), |o| kind_icon(o.kind));
        let name = |id: &Id| if m.objects.contains_key(id) { m.path_of(id) } else { crate::architecture::history::name_in(m, id).unwrap_or_default() };
        for d in &a.dead {
            let what = if d.link.is_some() { t("arch.dead_link", "A link to code") } else { t("arch.dead_place", "A place in the code") };
            out.push(Line { key: format!("d:{}:{}", d.object, d.link.clone().unwrap_or_else(|| d.place.told())), icon: icon(&d.object), name: name(&d.object), what: what.into(), at: d.place.told(), bad: true });
        }
        let url = |of: &Id, link: &Id| {
            let l = m.objects.get(of).map(|o| &o.links).or_else(|| m.connections.get(of).map(|c| &c.links)).or_else(|| m.decisions.get(of).map(|d| &d.links))?;
            l.iter().find(|l| l.id == *link).map(|l| l.url.clone())
        };
        for (of, link) in self.looked().map(|l| &l.dead).into_iter().flatten() {
            if let Some(u) = url(of, link) {
                out.push(Line { key: format!("d:{of}:{link}"), icon: icon(of), name: name(of), what: t("arch.dead_file", "A file on this computer").into(), at: u, bad: true });
            }
        }
        for (of, l) in web_links(m) {
            match self.architecture.code.answers.get(&l.1) {
                Some(Answer::Gone) => out.push(Line { key: format!("d:{of}:{}", l.0), icon: icon(&of), name: name(&of), what: t("arch.dead_page", "Nothing there, or only for whoever is signed in").into(), at: l.1, bad: true }),
                Some(Answer::Unclear(e)) => out.push(Line { key: format!("d:{of}:{}", l.0), icon: icon(&of), name: name(&of), what: fill("arch.unclear_page", "Nobody can tell: {why}", &[("why", e)]), at: l.1, bad: false }),
                _ => {}
            }
        }
        out.sort_by_cached_key(|l| (plain_name(&l.name), l.at.clone()));
        out.dedup_by(|a, b| a.key == b.key);
        out
    }

    /// The rows as they're seen, made once for each change.
    fn code_rows(&mut self, a: &Against) -> Arc<Lines> {
        let c = &self.architecture.code;
        let Some((g, m)) = self.session().map(|s| (s.graph().clone(), s.model())) else { return Arc::new(Lines { rows: vec![], dead: 0 }) };
        let key: Shown = (g, c.part, c.search.clone(), c.with_passed, c.looks);
        if let Some((k, l)) = &c.lines
            && Arc::ptr_eq(&k.0, &key.0) && (k.1, &k.2, k.3, k.4) == (key.1, &key.2, key.3, key.4)
        {
            return l.clone();
        }
        let l = Arc::new(Lines { rows: self.code_lines(a), dead: self.dead_links(m, a).len() });
        self.architecture.code.lines = Some((key, l.clone()));
        l
    }

    /// What the links say, read once for each change.
    fn code_linked(&mut self, m: &Model) -> Arc<Linked> {
        let g = self.session().map(|s| s.graph().clone());
        if let (Some((k, l)), Some(g)) = (&self.architecture.code.linked, &g)
            && Arc::ptr_eq(k, g)
        {
            return l.clone();
        }
        let pages = web_links(m).into_iter().map(|l| l.1.1).filter(|u| repository_or_page(u)).collect();
        let l = Arc::new(Linked { unknown: unknown_repositories(m), pages });
        self.architecture.code.linked = g.map(|g| (g, l.clone()));
        l
    }

    fn code_lines(&self, a: &Against) -> Vec<Line> {
        let Some(m) = self.session().map(|s| s.model()) else { return vec![] };
        let c = &self.architecture.code;
        let place = |p: &Option<Place>| p.as_ref().map(|p| self.place_text(m, p)).unwrap_or_default();
        let new = |n: &New, passed: bool| Line {
            key: format!("n:{}", n.key()), icon: kind_icon(n.kind), name: n.name.clone(),
            what: if passed { m.landscape.code.passed.iter().find(|(k, _)| n.key() == **k || n.key().starts_with(&format!("{k}/"))).map(|p| p.1.reason.clone()).unwrap_or_default() } else { format!("{} · {}", kind_word(n.kind), n.by) },
            at: place(&Some(Place { repository: n.repository.clone(), path: n.path.clone(), ..Default::default() })), bad: false,
        };
        let mut out: Vec<Line> = match c.part {
            Part::New => a.new.iter().map(|n| new(n, false)).chain(a.passed.iter().filter(|_| c.with_passed).map(|n| new(n, true))).collect(),
            Part::Links => self.dead_links(m, a),
            p => a.rows.iter().filter(|r| matches!(r.state, State::Found(_)) == (p == Part::Found) && r.state != State::NotLooked).filter_map(|r| {
                let o = m.objects.get(&r.object)?;
                let what = match r.state {
                    State::Gone => t("arch.state_gone", "Nothing is there any more"),
                    State::Unknown => t("arch.state_unknown", "Not said, and no folder fits"),
                    State::NotLooked => "",
                    State::Found(By::Place) => t("arch.state_place", "Where it says"),
                    State::Found(By::Name) => t("arch.state_name", "By its name"),
                    State::Found(By::Parts) => t("arch.state_parts", "By its parts"),
                };
                Some(Line { key: format!("o:{}", r.object), icon: kind_icon(o.kind), name: m.path_of(&r.object), what: what.into(), at: place(&r.place), bad: r.state == State::Gone })
            }).collect(),
        };
        let text = plain_name(&c.search);
        out.retain(|l| text.is_empty() || plain_name(&l.name).contains(&text) || plain_name(&l.at).contains(&text));
        out
    }

    /// Where something is, with the repository if there are several.
    pub(super) fn place_text(&self, m: &Model, p: &Place) -> String {
        let all = &m.landscape.code.repositories;
        let name = all.get(&p.repository).map_or(t("arch.repository_gone", "a repository that's gone"), |r| r.name.as_str());
        let branch = if p.branch.is_empty() { String::new() } else { format!(" ({})", p.branch) };
        if all.len() == 1 && all.contains_key(&p.repository) && !p.path.is_empty() { format!("{}{branch}", p.told()) } else { if p.path.is_empty() { format!("{name}{branch}") } else { format!("{name}: {}{branch}", p.told()) } }
    }

    fn code_table(&mut self, ui: &mut Ui, a: &Against) {
        let made = self.code_rows(a);
        let rows = &made.rows;
        let mut table = std::mem::take(&mut self.architecture.code.table);
        table.chosen.keep(|k| rows.iter().any(|r| r.key == *k));
        count_line(ui, rows.len(), rows.len(), table.chosen.ids.len());
        if rows.is_empty() {
            let none = self.architecture.code.search.is_empty();
            let about = match self.architecture.code.part {
                Part::Missing => (t("arch.all_found", "All of it was found"), t("arch.all_found_about", "Everything in the model that's to be in the code is there.")),
                Part::New => (t("arch.none_new", "Nothing is missing in the model"), t("arch.none_new_about", "No folder looks like an app or a component that the model doesn't have.")),
                Part::Links => (t("arch.no_dead_links", "No link leads nowhere"), t("arch.no_dead_links_about", "As far as files go. Pages on the web are only asked for if you say so, at the right.")),
                Part::Found => (t("arch.none_found", "Nothing was found"), t("arch.none_found_about", "Say at an object where it is in the code, or give a folder the name that it has.")),
            };
            if nothing_here(ui, none, about) {
                self.architecture.code.search.clear();
            }
            self.architecture.code.table = table;
            return;
        }
        let ids: Vec<Id> = rows.iter().map(|r| r.key.clone()).collect();
        if self.dialog.is_none() {
            table.keys(ui, &ids);
        }
        let cols = [Col { name: t("arch.name", "Name"), width: -2.0, sort: None }, Col { name: if self.architecture.code.part == Part::New { t("arch.told_by", "Told by") } else { t("arch.what_became", "What came of it") }, width: -1.7, sort: None }, Col { name: t("arch.where", "Where"), width: -2.0, sort: None }];
        let modifiers = ui.input(|i| i.modifiers);
        let mut chosen = std::mem::take(&mut table.chosen);
        let mut show = None;
        table.show(ui, &cols, rows.len(), |ui, i, r, cells| {
            let l = &rows[i];
            let on = chosen.has(&l.key);
            let resp = ground(ui, r, &l.key, &format!("{}: {}, {}", l.name, l.what, l.at), on);
            let (ink, weak) = (ui.visuals().text_color(), ui.visuals().weak_text_color());
            icons::paint(ui.painter(), square(cells[0].left() + 8.0, r, 15.0), l.icon, ink, 1.2);
            cell(ui.painter(), cells[0].with_min_x(cells[0].left() + 21.0), &visual(&l.name), ink, 13.5);
            cell(ui.painter(), cells[1], &visual(&l.what), if l.bad { bad(ui) } else { weak }, 12.5);
            cell(ui.painter(), cells[2], &visual(&l.at), weak, 12.5);
            if resp.double_clicked() {
                show = Some(l.key.clone());
            } else if resp.clicked() {
                chosen.click(&ids, &l.key, modifiers);
            }
        });
        table.chosen = chosen;
        self.architecture.code.table = table;
        if let Some(o) = show.as_deref().and_then(|k| k.strip_prefix("o:")) {
            self.show_row(Kind::Object, o);
        }
    }

    fn code_pane(&mut self, ui: &mut Ui, a: &Against) {
        let ids = self.architecture.code.table.chosen.ids.clone();
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        match self.architecture.code.part {
            Part::New => self.new_pane(ui, a, &m, &ids),
            Part::Links => self.links_pane(ui, a, &m, &ids),
            p => self.rows_pane(ui, a, &m, &ids, p),
        }
        ui.add_space(12.0);
    }

    fn rows_pane(&mut self, ui: &mut Ui, a: &Against, m: &Model, ids: &[Id], part: Part) {
        let rows: Vec<_> = ids.iter().filter_map(|k| a.rows.iter().find(|r| Some(r.object.as_str()) == k.strip_prefix("o:"))).cloned().collect();
        let by_name: Vec<_> = rows.iter().filter(|r| r.state == State::Found(By::Name) && r.place.is_some()).cloned().collect();
        match &rows[..] {
            [] => {
                ui.add_space(24.0);
                let about = match part {
                    Part::Missing => t("arch.missing_about", "What the model has and the code doesn't, as far as the names and places of files tell. Choose one to say where it is, or that it's gone."),
                    _ => t("arch.found_about", "What was found, and by what. Something that was only found by its name can keep the place, so that it's found by that from then on, also if it's renamed."),
                };
                ui.label(RichText::new(about).weak());
                self.name_places(ui, a);
                return;
            }
            [r] => {
                let Some(o) = m.objects.get(&r.object) else { return };
                wrapped(ui, &m.path_of(&o.id), |t| t.size(15.0));
                ui.label(RichText::new(kind_word(o.kind)).size(12.0).weak());
                if Self::way(ui, kind_icon(o.kind), t("arch.show_object", "Show the object"), true) {
                    return self.show_row(Kind::Object, &o.id);
                }
                self.place_part(ui, &o.id);
                if matches!(r.state, State::Gone | State::Unknown) && !self.view {
                    head(ui, t("arch.or_else", "Or else"));
                    if ui.button(t("arch.mark_removed", "It was removed")).on_hover_text(t("arch.mark_removed_about", "Its status says so then. It stays in the model")).clicked() {
                        self.patch("Mark as removed", Kind::Object, &o.id, json!({ "status": Status::Removed }));
                    }
                    if ui.button(t("arch.mark_planned", "It isn't there yet")).clicked() {
                        self.patch("Mark as planned", Kind::Object, &o.id, json!({ "status": Status::Future }));
                    }
                }
            }
            several => {
                ui.label(RichText::new(fill("arch.selected", "{count} selected", &[("count", &several.len().to_string())])).strong());
            }
        }
        if !by_name.is_empty() && !self.view {
            ui.add_space(6.0);
            let label = fill("arch.keep_places", "Keep where they were found ({n})", &[("n", &by_name.len().to_string())]);
            if first_button(ui, &label, vec2(ui.available_width(), 28.0)).clicked() {
                self.keep_places(&by_name);
            }
        }
    }

    fn name_places(&mut self, ui: &mut Ui, a: &Against) {
        let all: Vec<_> = a.rows.iter().filter(|r| r.state == State::Found(By::Name) && r.place.is_some()).cloned().collect();
        if self.architecture.code.part == Part::Found && !all.is_empty() && !self.view {
            ui.add_space(8.0);
            let label = fill("arch.keep_all_places", "Keep all that were found by name ({n})", &[("n", &all.len().to_string())]);
            if ui.button(label).clicked() {
                self.keep_places(&all);
            }
        }
    }

    fn keep_places(&mut self, rows: &[crate::architecture::code::Row]) {
        let commands: Vec<Command> = rows.iter().filter_map(|r| Some(Command::Patch { kind: Kind::Object, id: r.object.clone(), fields: fields(json!({ "places": [r.place.clone()?] })) })).collect();
        self.carry_out("Say where things are in the code", commands);
    }

    /// What isn't in the model: what it'd be, what it'd be in, and the ways to add it.
    fn new_pane(&mut self, ui: &mut Ui, a: &Against, m: &Model, ids: &[Id]) {
        let find = |l: &[New]| -> Vec<New> { ids.iter().filter_map(|k| l.iter().find(|n| Some(n.key()) == k.strip_prefix("n:").map(String::from))).cloned().collect() };
        let (chosen, passed) = (find(&a.new), find(&a.passed));
        if chosen.is_empty() && passed.is_empty() {
            ui.add_space(24.0);
            let about = t("arch.new_about", "Folders that look like an app or a component, by files such as package.json, go.mod or Dockerfile, and by where they are. The model doesn't have them. Choose some, also several with Ctrl or Shift, to add them, or say why they aren't in there.");
            ui.label(RichText::new(about).weak());
            return;
        }
        if !passed.is_empty() {
            head(ui, t("arch.left_out_of_it", "Left out of the model"));
            for n in &passed {
                ui.label(visual(&n.path));
            }
            if !self.view && ui.button(t("arch.not_left_out", "Don't leave out any more")).clicked() {
                let all = &m.landscape.code.passed;
                let gone: serde_json::Map<_, _> = passed.iter().flat_map(|n| all.keys().filter(|k| n.key() == **k || n.key().starts_with(&format!("{k}/")))).map(|k| (k.clone(), json!(null))).collect();
                self.patch_landscape("Don't leave a folder out any more", json!({ "code": { "passed": gone } }));
            }
            return;
        }
        ui.label(RichText::new(if let [one] = &chosen[..] { visual(&one.name) } else { fill("arch.selected", "{count} selected", &[("count", &chosen.len().to_string())]) }).size(15.0));
        let own = |o: &&Arc<crate::architecture::Object>| matches!(o.kind, ObjectKind::System | ObjectKind::App);
        for n in chosen.iter().take(12) {
            head(ui, &format!("{} · {}", visual(&n.name), if n.path.is_empty() { "/" } else { &n.path }));
            let key = n.key();
            let now = self.architecture.code.parents.get(&key).or(n.parent.as_ref()).filter(|p| m.objects.contains_key(*p)).cloned();
            let all = all_or(ui, now.as_ref(), || m.objects.values().filter(own).map(|o| listed(m, o)).collect());
            let label = fill("arch.part_of_what", "What {name} is part of", &[("name", &n.name)]);
            match search_pick(ui, &format!("parent {key}"), &label, now.as_ref(), t("arch.own_system", "A system by itself"), all, false) {
                Some(Picked::One(p)) => drop(self.architecture.code.parents.insert(key, p)),
                Some(Picked::Nothing) => {
                    // the root of the domain that's shown first says so
                    let d = m.landscape.default_domain.as_ref().and_then(|d| m.domains.get(d)).or(m.domains.values().next());
                    if let Some(d) = d { self.architecture.code.parents.insert(key, d.root.clone()); }
                }
                _ => {}
            }
        }
        if chosen.len() > 12 {
            ui.label(RichText::new(fill("arch.n_more", "{n} more", &[("n", &(chosen.len() - 12).to_string())])).size(12.0).weak());
        }
        if self.view {
            return;
        }
        let (parents, g) = (self.architecture.code.parents.clone(), self.session().map(|s| s.graph().clone()));
        let Some(g) = g else { return };
        // what would come of it, to be seen before
        let (commands, made) = taken(m, &g, &chosen, &parents, &mut new_id);
        if let Ok(after) = crate::architecture::tried(m, &commands, 0) {
            head(ui, t("arch.would_add", "This would be added"));
            for id in made.iter().take(12) {
                let Some(o) = after.objects.get(id) else { continue };
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    let (r, _) = ui.allocate_exact_size(vec2(15.0, 18.0), Sense::hover());
                    icons::paint(ui.painter(), r, kind_icon(o.kind), ui.visuals().text_color(), 1.2);
                    ui.add(egui::Label::new(RichText::new(visual(&after.path_of(id))).size(12.5)).truncate());
                });
            }
        }
        ui.add_space(6.0);
        let label = t("arch.propose_these", "Propose it");
        if first_button(ui, label, vec2(ui.available_width(), 28.0)).on_hover_text(t("arch.propose_these_about", "A proposal has a copy of the model with these in it. You look at it, change what's to be changed, and merge it")).clicked() {
            return self.propose_new(commands, &chosen);
        }
        if ui.add_sized(vec2(ui.available_width(), 26.0), egui::Button::new(t("arch.add_right_away", "Add it right away"))).clicked() {
            let one = if let [one] = &chosen[..] { format!("Add {} from the code", one.name) } else { format!("Add {} things from the code", chosen.len()) };
            if self.carry_out(&one, commands) {
                self.architecture.code.table.chosen.clear();
            }
            return;
        }
        head(ui, t("arch.leave_out", "Leave it out of the model"));
        let label = t("arch.leave_out_why", "Why it isn't in there");
        let reason = &mut self.architecture.code.reason;
        let e = ui.add(egui::TextEdit::multiline(reason).desired_rows(2).desired_width(f32::INFINITY).hint_text(label).char_limit(500));
        e.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, label));
        let said = reason.trim().to_string();
        if ui.add_enabled(!said.is_empty(), egui::Button::new(t("arch.leave_out_button", "Leave out"))).on_disabled_hover_text(t("arch.leave_say_why", "Say why first")).clicked() {
            reason.clear();
            let author = self.session().map(|s| s.author.clone()).unwrap_or_default();
            let all: serde_json::Map<_, _> = chosen.iter().map(|n| (n.key(), json!({ "reason": said, "author": author, "time": now_ms() }))).collect();
            self.patch_landscape("Leave folders out of the model", json!({ "code": { "passed": all } }));
        }
    }

    /// Makes a proposal of what's new, and shows it.
    fn propose_new(&mut self, commands: Vec<Command>, new: &[New]) {
        let n = new.len();
        let name = if let [one] = new { format!("{} from the code", one.name) } else { format!("{n} things from the code") };
        let about: String = new.iter().take(50).map(|n| format!("{}: {} ({})\n", n.name, if n.path.is_empty() { "/" } else { &n.path }, n.by)).collect();
        let Some(id) = self.session_mut().map(|s| s.new_draft(&name, &format!("Found in the code, and not in the model.\n\n{about}"))) else { return };
        self.open_draft(&id);
        let made: Vec<Id> = commands.iter().filter_map(|c| if let Command::Put { record } = c { Some(record.id().into()) } else { None }).collect();
        if self.carry_out("Add what was found in the code", commands) {
            // what's new in a proposal is planned, but the code of these is there already
            let live = made.into_iter().map(|id| Command::Patch { kind: Kind::Object, id, fields: fields(json!({ "status": Status::Live })) }).collect();
            self.carry_out("It's there already", live);
            self.architecture.code.table.chosen.clear();
            self.tell(fill("arch.was_proposed", "“{name}” has it. Merge it once it's right", &[("name", &name)]));
            self.architecture.drafts.chosen = Some(id);
            self.turn_to(Page::Drafts);
        }
    }

    fn links_pane(&mut self, ui: &mut Ui, a: &Against, m: &Model, ids: &[Id]) {
        if let [key] = ids
            && let Some((of, link)) = key.strip_prefix("d:").and_then(|k| k.split_once(':'))
        {
            let (of, link) = (of.to_string(), link.to_string());
            let kind = if m.objects.contains_key(&of) { Kind::Object } else if m.connections.contains_key(&of) { Kind::Connection } else { Kind::Decision };
            wrapped(ui, &if kind == Kind::Object { m.path_of(&of) } else { m.name_of(kind, &of) }, |t| t.size(15.0));
            if let Some(l) = self.dead_links(m, a).into_iter().find(|l| l.key == *key) {
                wrapped(ui, &format!("{}: {}", l.what, l.at), |t| t.size(12.5).weak());
            }
            if kind != Kind::Decision && Self::way(ui, if kind == Kind::Object { Page::Objects.icon() } else { Page::Connections.icon() }, t("arch.show_it", "Show it"), true) {
                return self.show_row(kind, &of);
            }
            if kind == Kind::Object {
                self.place_part(ui, &of);
            }
            if kind != Kind::Decision {
                self.link_part(ui, kind, &of);
            }
            let _ = link;
            return;
        }
        ui.add_space(12.0);
        ui.label(RichText::new(t("arch.links_about", "Places and links to code that lead nowhere in the folders here, and links to files of this computer that are gone.")).weak());
        if crate::IN_A_PAGE {
            return;
        }
        head(ui, t("arch.on_the_web", "On the web"));
        let linked = self.code_linked(m);
        let all = &linked.pages;
        let hosts: BTreeSet<String> = all.iter().filter_map(|u| Some(u.split_once("://")?.1.split('/').next()?.to_string())).collect();
        if all.is_empty() {
            ui.label(RichText::new(t("arch.no_web_links", "There are no links to pages in the model.")).weak());
            return;
        }
        let shown = hosts.iter().take(6).cloned().collect::<Vec<_>>().join(", ");
        let v = [("n", all.len().to_string()), ("hosts", if hosts.len() > 6 { format!("{shown} +{}", hosts.len() - 6) } else { shown })];
        let v: Vec<(&str, &str)> = v.iter().map(|(a, b)| (*a, b.as_str())).collect();
        wrapped(ui, &fill("arch.web_links_about", "{n} links lead to {hosts}. They're only asked for if you press the button, without signing in anywhere. A page that only some may see looks as if it weren't there.", &v), |t| t.size(12.5).weak());
        if self.architecture.code.asked.is_some() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(t("arch.asking_web", "Asking…"));
            });
        } else if ui.button(t("arch.ask_web", "Ask for these pages")).clicked() {
            let (send, r) = channel();
            let ctx = ui.ctx().clone();
            let all: Vec<String> = all.iter().take(MOST_ASKED).cloned().collect();
            std::thread::spawn(move || {
                let _ = send.send(ask_pages(&all));
                ctx.request_repaint();
            });
            self.architecture.code.asked = Some(r);
        } else if !self.architecture.code.answers.is_empty() {
            let there = self.architecture.code.answers.values().filter(|a| **a == Answer::There).count();
            ui.label(RichText::new(fill("arch.web_there", "{n} were there", &[("n", &there.to_string())])).size(12.5));
        }
    }

    // ------------------------------------------------------------------------ at an object

    /// Where an object is in the code. Links to code count as well, and say so.
    pub(super) fn place_part(&mut self, ui: &mut Ui, of: &str) {
        let Some((m, project)) = self.session().map(|s| (s.model().clone(), s.path.clone())) else { return };
        let Some(o) = m.objects.get(of).cloned().filter(|o| crate::architecture::code::has_places(o.kind)) else { return };
        let all = &m.landscape.code.repositories;
        let edit = !self.view;
        let linked: Vec<&crate::architecture::Link> = o.links.iter().filter(|l| is_code_link(&m, l)).collect();
        if o.places.is_empty() && linked.is_empty() && !edit {
            return;
        }
        let _ = project;
        head(ui, t("arch.in_code", "In the code"));
        let folders = self.code_folders();
        let mut wanted = None;
        for (i, p) in o.places.iter().enumerate() {
            let text = self.place_text(&m, p);
            let gone = self.looked().and_then(|l| l.trees.get(&p.repository)).and_then(|t| t.as_ref().ok()).is_some_and(|t| !t.has(&p.path));
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width() - 26.0, 24.0), Sense::click());
                let label = if gone { format!("{text}, {}", t("arch.state_gone", "Nothing is there any more")) } else { text.clone() };
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, &label));
                let v = ui.visuals();
                if resp.hovered() || resp.has_focus() {
                    ui.painter().rect_filled(r, 5.0, v.widgets.inactive.bg_fill);
                }
                let ink = if gone || !all.contains_key(&p.repository) { bad(ui) } else { v.text_color() };
                icons::paint(ui.painter(), square(r.left() + 10.0, r, 14.0), CODE, ink, 1.2);
                cell(ui.painter(), r.with_min_x(r.left() + 23.0), &visual(&text), ink, 13.0);
                let web = address_of(all, p);
                let resp = resp.on_hover_text(visual(web.as_deref().unwrap_or(&text)));
                if resp.clicked() && let Some(u) = &web {
                    self.ask_open(u);
                }
                let b = icon_button(ui, icons::MORE, &fill("arch.change_place", "Change {name}", &[("name", &text)]), false, true, 24.0, "");
                egui::Popup::menu(&b).show(|ui| {
                    ui.set_width(200.0);
                    if let Some(u) = &web && item(ui, t("arch.open_on_web", "Open on the web…"), "") {
                        self.ask_open(u);
                    }
                    if let Some(f) = folders.get(&p.repository).filter(|_| !crate::IN_A_PAGE) && item(ui, t("arch.open_here", "Open on this computer…"), "") {
                        // what's in a file from elsewhere leads nowhere else
                        self.ask_open(&Path::new(f).join(tidy(&p.path).unwrap_or_default()).to_string_lossy());
                    }
                    if item(ui, t("arch.copy_path", "Copy the path"), "") {
                        ui.ctx().copy_text(p.told());
                    }
                    if edit && item(ui, t("arch.edit_place", "Another place…"), "") {
                        let text = if p.path.is_empty() { String::new() } else { p.told() };
                        self.architecture.code.placing = Some(Placing { object: o.id.clone(), instead: Some(i), repository: p.repository.clone(), text, fresh: true });
                    }
                    if edit && danger_item(ui, t("arch.remove_place", "Take it away")) {
                        let mut l = o.places.clone();
                        l.remove(i);
                        wanted = Some(l);
                    }
                });
            });
        }
        for l in linked {
            let name = if l.name.is_empty() { &l.url } else { &l.name };
            ui.label(RichText::new(fill("arch.by_link", "also by the link “{name}”", &[("name", name)])).size(12.0).weak());
        }
        if let Some(l) = wanted {
            return self.patch("Take away a place in the code", Kind::Object, of, json!({ "places": if l.is_empty() { json!(null) } else { json!(l) } }));
        }
        if !edit {
            return;
        }
        if self.architecture.code.placing.as_ref().is_some_and(|p| p.object == of) {
            return self.placing(ui, &m, &o);
        }
        if all.is_empty() {
            if Self::way(ui, CODE, t("arch.which_repository", "Say first which repository…"), true) {
                self.turn_to(Page::Code);
            }
        } else if ui.add(egui::Button::new(RichText::new(t("arch.add_place", "Say where it is")).size(13.0)).min_size(vec2(ui.available_width(), 24.0))).clicked() {
            // where what it's in is, as it's most likely in there
            let near = m.above(of).iter().find_map(|a| crate::architecture::code::places_of(&m, a).into_iter().next()).map(|p| p.0);
            let repository = near.as_ref().map(|p| p.repository.clone()).or_else(|| all.keys().next().cloned()).unwrap_or_default();
            let text = near.filter(|p| !p.path.is_empty() && p.line.is_none()).map(|p| format!("{}/", p.path)).unwrap_or_default();
            self.architecture.code.placing = Some(Placing { object: of.into(), instead: None, repository, text, fresh: true });
        }
    }

    fn placing(&mut self, ui: &mut Ui, m: &Model, o: &crate::architecture::Object) {
        let Some(mut p) = self.architecture.code.placing.take() else { return };
        let all = &m.landscape.code.repositories;
        if all.len() > 1 {
            let names: Vec<(Id, String)> = all.iter().map(|(i, r)| (i.clone(), r.name.clone())).collect();
            if let Some(r) = pick(ui, "place repository", t("arch.repository", "Repository"), &p.repository, &names) {
                p.repository = r;
            }
        }
        let label = t("arch.place_path", "A folder or a file, from the top of the repository on");
        let e = ui.add(egui::TextEdit::singleline(&mut p.text).desired_width(f32::INFINITY).hint_text("services/api/main.go:12").char_limit(1000));
        e.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, label));
        if std::mem::take(&mut p.fresh) {
            e.request_focus();
            e.scroll_to_me(Some(egui::Align::Center));
        }
        let read = typed(&p.text);
        // names that go on from what's typed, once a folder was looked through
        let tree = self.looked().and_then(|l| l.trees.get(&p.repository)).and_then(|t| t.as_ref().ok()).cloned();
        let mut take = None;
        if let Some(t_) = &tree {
            let (dir, start) = p.text.rsplit_once('/').unwrap_or(("", &p.text));
            let (dir, start) = (tidy(dir).unwrap_or_default(), start.to_lowercase());
            let mut near: Vec<String> = t_.folder(&dir).map(|f| f.folders.iter().filter(|f| f.to_lowercase().starts_with(&start)).cloned().collect()).unwrap_or_default();
            near.sort();
            let there = read.as_ref().is_some_and(|(x, _)| t_.has(x));
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(4.0, 3.0);
                for n in near.iter().take(8) {
                    if ui.small_button(visual(n)).clicked() {
                        take = Some(if dir.is_empty() { format!("{n}/") } else { format!("{dir}/{n}/") });
                    }
                }
            });
            if !there && !p.text.trim().is_empty() {
                ui.label(RichText::new(t("arch.not_there", "There's nothing at this place in the folder here")).size(12.0).weak());
            }
        }
        if read.is_none() {
            ui.label(RichText::new(t("arch.bad_place", "It begins at the top of the repository and stays in there, as in services/api")).size(12.0).color(bad(ui)));
        }
        let mut keep = true;
        ui.horizontal(|ui| {
            let entered = e.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            let ok = ui.add_enabled(read.is_some(), egui::Button::new(t("arch.save", "Save"))).clicked();
            if (ok || entered) && let Some((path, line)) = &read {
                let mut l = o.places.clone();
                let old = p.instead.and_then(|i| l.get(i).cloned()).unwrap_or_default();
                let n = Place { repository: p.repository.clone(), path: path.clone(), line: *line, branch: old.branch.clone(), extra: old.extra.clone() };
                match p.instead.filter(|i| *i < l.len()) {
                    Some(i) => l[i] = n,
                    None if !l.contains(&n) => l.push(n),
                    None => {}
                }
                self.patch("Say where it is in the code", Kind::Object, &o.id, json!({ "places": l }));
                keep = false;
            }
            if ui.button(t("buttons.cancel", "Cancel")).clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                keep = false;
            }
        });
        if let Some(x) = take {
            p.text = x;
            p.fresh = true;
        }
        if keep {
            self.architecture.code.placing = Some(p);
        }
    }

    /// What AI apps get to know of the last look, or that one was begun.
    pub(crate) fn code_told(&mut self, project: usize, most: usize) -> serde_json::Value {
        let ctx = egui::Context::default();
        let front = self.arch.as_ref().map(|v| v.project);
        if front != Some(self.projects[project].key) {
            return json!({ "state": "elsewhere", "next": "Ask the user to bring a tab of this project to the front. Folders are only looked through for that one" });
        }
        if self.code_folders().is_empty() {
            return json!({ "state": "no-folders", "next": "No folder was chosen for a repository. The user does that on the page Code of the app. excalipanel-cli check does the same for a folder" });
        }
        let busy = self.hears_of_code(&ctx);
        if !busy && self.looked().is_none() {
            self.look_at_code();
        }
        let Some(a) = self.code_against().filter(|_| !busy) else { return json!({ "state": "looking", "next": "The folders are being looked through. Ask again in a few seconds" }) };
        let Some(m) = self.session().map(|s| s.model()) else { return json!(null) };
        let rows = |f: &dyn Fn(State) -> bool| -> Vec<serde_json::Value> { a.rows.iter().filter(|r| f(r.state)).take(most).map(|r| json!({ "id": r.object, "path": m.path_of(&r.object), "state": r.state.id(), "place": r.place.as_ref().map(|p| p.told()) })).collect() };
        json!({
            "state": "done", "number": a.number(), "found": a.found, "counted": a.counted, "all_looked_at": !a.cut,
            "not_found": rows(&|s| matches!(s, State::Gone | State::Unknown)), "found_objects": rows(&|s| matches!(s, State::Found(_))),
            "not_in_the_model": a.new.iter().take(most).map(|n| json!({ "path": n.path, "type": n.kind, "name": n.name, "told_by": n.by, "in": n.parent })).collect::<Vec<_>>(),
        })
    }

    /// For tests: what was looked through is there at once.
    #[doc(hidden)]
    pub fn finish_looking(&mut self) {
        let ctx = egui::Context::default();
        for _ in 0..600 {
            if !self.hears_of_code(&ctx) {
                return;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// For tests, as if the web had said so.
    #[doc(hidden)]
    pub fn web_said(&mut self, l: &[(&str, Answer)]) {
        self.architecture.code.answers.extend(l.iter().map(|(u, a)| (u.to_string(), a.clone())));
        self.architecture.code.looks += 1;
    }
}

/// How many pages are asked for at once.
const MOST_ASKED: usize = 300;

/// All links to pages on the web, with what they're at.
fn web_links(m: &Model) -> Vec<(Id, (Id, String))> {
    let all = m.objects.values().map(|o| (&o.id, &o.links)).chain(m.connections.values().map(|c| (&c.id, &c.links))).chain(m.decisions.values().map(|d| (&d.id, &d.links)));
    all.flat_map(|(of, l)| l.iter().filter_map(move |l| if let links::Target::Web(u) = links::target(&l.url) { Some((of.clone(), (l.id.clone(), u))) } else { None })).collect()
}

fn repository_or_page(u: &str) -> bool {
    u.starts_with("https://") || u.starts_with("http://")
}

/// Asks for pages without getting them, one after the other for each host. Nothing is sent but the address.
fn ask_pages(all: &[String]) -> Vec<(String, Answer)> {
    #[cfg(target_arch = "wasm32")]
    return all.iter().map(|u| (u.clone(), Answer::Unclear(String::new()))).collect();
    #[cfg(not(target_arch = "wasm32"))]
    {
        let agent = crate::shared::agent_for_pages();
        let one = |u: &String| {
            let ask = |head: bool| {
                let r = if head { agent.head(u).call() } else { agent.get(u).header("range", "bytes=0-0").call() };
                r.map(|r| r.status().as_u16())
            };
            let status = match ask(true) {
                // some only answer to the usual way
                Ok(405 | 501 | 403) => ask(false),
                x => x,
            };
            match status {
                Ok(404 | 410) => Answer::Gone,
                Ok(200..=399) => Answer::There,
                Ok(401 | 403) => Answer::Unclear(t("arch.web_sign_in", "it's only for whoever is signed in").into()),
                Ok(n) => Answer::Unclear(format!("{n}")),
                Err(e) => Answer::Unclear(e.to_string().chars().take(100).collect()),
            }
        };
        // a few at a time, so that nobody takes it for more than it is
        let next = std::sync::atomic::AtomicUsize::new(0);
        let work = || {
            let mut out = vec![];
            while let Some(u) = all.get(next.fetch_add(1, Ordering::Relaxed)) {
                out.push((u.clone(), one(u)));
            }
            out
        };
        std::thread::scope(|s| {
            let l: Vec<_> = (0..4).map(|_| s.spawn(work)).collect();
            l.into_iter().filter_map(|h| h.join().ok()).flatten().collect()
        })
    }
}


#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use std::io::{Read, Write};

    /// A page that's there, one that's gone, one that only answers to the usual way, one for whoever is signed in, and nobody at all.
    #[test]
    fn pages_are_asked_for_and_nothing_is_said_about_who_asks() {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let at = format!("http://{}", l.local_addr().unwrap());
        let (send, seen) = channel();
        std::thread::spawn(move || {
            for s in l.incoming().take(5) {
                let (mut s, mut b, mut n) = (s.unwrap(), [0u8; 4096], 0);
                while !b[..n].windows(4).any(|w| w == b"\r\n\r\n") {
                    n += s.read(&mut b[n..]).unwrap();
                }
                let text = String::from_utf8_lossy(&b[..n]).into_owned();
                let status = match text.split(' ').take(2).collect::<Vec<_>>()[..] {
                    [_, "/there"] | ["GET", "/odd"] => "200 OK",
                    [_, "/odd"] => "405 Method Not Allowed",
                    [_, "/closed"] => "401 Unauthorized",
                    _ => "404 Not Found",
                };
                write!(s, "HTTP/1.1 {status}\r\ncontent-length: 0\r\nconnection: close\r\n\r\n").unwrap();
                let _ = send.send(text);
            }
        });
        let of = |p: &str| ask_pages(&[format!("{at}{p}")]).remove(0).1;
        assert_eq!([of("/there"), of("/gone"), of("/odd")], [Answer::There, Answer::Gone, Answer::There]);
        assert!(matches!(of("/closed"), Answer::Unclear(_)));
        assert!(matches!(ask_pages(&["http://127.0.0.1:9/".into()])[0].1, Answer::Unclear(_)));
        let said: String = seen.try_iter().collect::<String>().to_lowercase();
        assert!(!said.contains("cookie") && !said.contains("authorization") && !said.contains("referer"), "{said}");
    }
}
