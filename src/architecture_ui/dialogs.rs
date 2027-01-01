//! What's asked for in a window of its own.

use super::kind_word;
use crate::app::{App, Dialog};
use crate::architecture::{ChangeSet, Command, Diagram, DiagramGroup, Id, Kind, Level, Model, Object, Record, domain_records, would};
use crate::lang::{fill, fill_plain, t, visual};
use crate::model::{new_id, now_ms};
use crate::ui::{BAD, bad, first_button, wrapped};
use egui::{Key, RichText, Ui, vec2};
use std::sync::Arc;

pub enum ArchitectureDialog {
    NewProject { landscape: String, domain: String, diagram: String, fresh: bool },
    /// With the levels that it can have there, and for a deployment diagram the environment, or the name of a new one.
    NewDiagram { scope: Id, inside: String, level: Level, levels: Vec<Level>, environment: Option<Id>, place: String, name: String, fresh: bool, problem: Option<String> },
    NewEnvironment(super::NewEnvironment),
    /// On which node of an environment something is to run.
    NewInstance { of: Id, environment: Id, node: Option<Id> },
    /// Where the code of something is.
    Source { of: Id, path: String, line: String, fresh: bool },
    NewDomain { name: String, fresh: bool, problem: Option<String> },
    /// A group of diagrams, with one to put in it.
    NewGroup { scope: Id, with: Option<Id>, name: String, fresh: bool, problem: Option<String> },
    /// The name of something, and its description if it has one.
    Details { kind: Kind, id: Id, name: String, description: Option<String>, fresh: bool, problem: Option<String> },
    /// What's looked for all over the project.
    Search(super::Search),
    History(super::HistoryDialog),
    /// Servers, and the landscapes that are shared there.
    Sharing(super::sharing::SharingDialog),
    Board(Box<super::boards_window::BoardDialog>),
    Draft(super::DraftDialog),
    /// What a shared landscape asks for before it's changed.
    Rules(super::reviews::RulesDialog),
    /// Why an admin gets around that, to merge a proposal or to change how things are now.
    Around { reason: String, merge: Option<Id>, fresh: bool },
    Release(Box<super::delivery::ReleaseDialog>),
    Memory(Box<super::memory::MemoryDialog>),
    /// A question about memories that an AI service is to answer.
    Answer(Box<super::memory_ask::Answering>),
    ReleaseHook(Box<super::delivery_hooks::HookDialog>),
    /// What's asked before it's looked at what runs, and the clusters that the server asks.
    Look(Box<super::runs::LookDialog>),
    Clusters(Box<super::runs::ClusterDialog>),
    Tile(Box<super::dashboards::TileDialog>),
    WebPage(Box<super::webpage::WebPageDialog>),
    Digest(Box<super::digests::DigestDialog>),
    /// Somebody who's to come to the organization that has the landscape.
    Invite(super::Inviting),
    /// What becomes of the steps that a change harms.
    Mend(super::mend::Mending),
    /// What to export, and how.
    Give(super::Giving),
    /// What shapes that are only drawn stand for.
    Shapes(super::shapes::Shapes),
    /// The examples to start from.
    Templates(super::Templates),
    /// Asks before the file of a landscape is deleted.
    DeleteLandscape { problem: Option<String> },
    /// Asks before a change that comes with others, or tells why it can't be made.
    Plan(super::relations::Asked),
    /// Asks before something is gone from the model, and tells what goes with it.
    Delete { kind: Kind, id: Id, name: String, gone: Vec<(String, Vec<String>)>, problem: Option<String> },
    Knowledge(super::KnowledgeDialog),
    /// Shows what an AI service would get, and then what it says.
    Assist(Box<super::Asking>),
    /// What somebody proposes, to be taken over or not.
    Review(Box<super::Review>),
}

pub fn level_word(l: Level) -> &'static str {
    let c4 = super::c4::words() == crate::architecture::Words::C4;
    match l {
        Level::Landscape if c4 => t("arch.c4_landscape_diagram", "System landscape diagram"),
        Level::Context if c4 => t("arch.c4_context_diagram", "System context diagram"),
        Level::App if c4 => t("arch.c4_container_diagram", "Container diagram"),
        Level::Landscape => t("arch.landscape_diagram", "Landscape diagram"),
        Level::Code => t("arch.code_diagram", "Code diagram"),
        Level::Deployment => t("arch.deployment_diagram", "Deployment diagram"),
        Level::Context => t("arch.context_diagram", "Context diagram"),
        Level::App => t("arch.app_diagram", "App diagram"),
        Level::Component => t("arch.component_diagram", "Component diagram"),
    }
}

/// A field with its name above. The first one gets the keyboard.
pub(super) fn field(ui: &mut Ui, label: &str, text: &mut String, fresh: Option<&mut bool>) -> egui::Response {
    ui.label(RichText::new(label).size(12.0));
    let edit = ui.add(egui::TextEdit::singleline(text).desired_width(f32::INFINITY).margin(egui::Margin::symmetric(8, 5)));
    edit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, label));
    if fresh.is_some_and(std::mem::take) {
        edit.request_focus();
    }
    edit
}

/// What a change does besides what it's for, in groups with a title. `asked` are those that it's for, and `changed` is
/// the title for others that only lose something.
pub(super) fn consequences(m: &Model, set: &ChangeSet, asked: &[Id], changed: &str) -> Vec<(String, Vec<String>)> {
    let mut gone: Vec<(String, Vec<String>)> = vec![];
    let mut note = |what: &str, name: String| match gone.iter_mut().find(|g| g.0 == what) {
        Some(g) => g.1.push(name),
        None => gone.push((what.into(), vec![name])),
    };
    for c in set.changes.iter().filter(|c| !asked.contains(&c.id)) {
        match (&c.before, &c.after) {
            (Some(Record::Object(o)), None) if o.kind == crate::architecture::ObjectKind::Instance => {
                note(t("arch.goes_instances", "Where it runs"), format!("{}: {}", m.place_name(&o.domain), m.path_of(&o.id)))
            }
            // it only has the name of something else
            (Some(Record::Object(a)), Some(Record::Object(b))) if a.kind == crate::architecture::ObjectKind::Instance && (Object { name: b.name.clone(), ..(**a).clone() }) == **b => {}
            (Some(Record::Object(o)), None) if o.kind != crate::architecture::ObjectKind::Root => {
                note(t("arch.goes_objects", "Objects inside it"), format!("{} ({})", o.name, kind_word(o.kind).to_lowercase()))
            }
            (Some(Record::Connection(k)), None) => note(t("arch.goes_connections", "Connections"), super::connection_name(m, &k.id)),
            (Some(Record::Diagram(d)), None) => note(t("arch.goes_diagrams", "Diagrams inside it"), d.name.clone()),
            (Some(Record::Diagram(d)), Some(_)) => note(t("arch.goes_from", "It disappears from"), d.name.clone()),
            (Some(r), None) if c.kind != Kind::Object => note(t("arch.goes_rest", "Also deleted"), m.title(r)),
            (Some(r @ Record::Connection(k)), Some(_)) if k.via.as_ref().is_some_and(|v| asked.contains(v)) => {
                note(t("arch.goes_via", "No longer goes through it"), m.title(r))
            }
            (Some(Record::Connection(k)), Some(_)) => note(changed, super::connection_name(m, &k.id)),
            (Some(r), Some(_)) => note(changed, m.title(r)),
            _ => {}
        }
    }
    // as they're looked for, and not by their ids
    gone.iter_mut().for_each(|g| g.1.sort_by_cached_key(|n| crate::architecture::plain_name(n)));
    gone
}

pub(super) fn consequence_list(ui: &mut Ui, gone: &[(String, Vec<String>)]) {
    /// More than this nobody reads.
    const MOST: usize = 100;
    egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
        for (what, names) in gone {
            ui.add_space(2.0);
            ui.label(RichText::new(format!("{what} ({})", names.len())).strong().size(13.0));
            for n in names.iter().take(MOST) {
                ui.label(RichText::new(format!("·  {}", visual(n))).size(13.0));
            }
            if names.len() > MOST {
                ui.label(RichText::new(fill("arch.and_more", ", and {count} more", &[("count", &(names.len() - MOST).to_string())]).trim_start_matches(", ")).size(13.0));
            }
        }
    });
}

fn entered(ui: &Ui, e: &egui::Response) -> bool {
    e.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter))
}

impl App {
    pub fn ask_new_project(&mut self) {
        self.settle();
        let landscape = t("arch.my_landscape", "My landscape").to_string();
        let domain = t("arch.default_domain", "Main").to_string();
        let diagram = t("arch.context", "Context").to_string();
        self.dialog = Some(Dialog::Architecture(ArchitectureDialog::NewProject { landscape, domain, diagram, fresh: true }));
    }

    /// Asks what a new diagram in an object is called. It's only made once that's answered.
    pub fn ask_new_diagram(&mut self, scope: &Object, level: Level) {
        let inside = self.session().map(|s| s.model().scope_name(&scope.id)).unwrap_or_default();
        self.ask_diagram_of(&scope.id, inside, level, scope.kind.levels().to_vec());
    }

    pub(super) fn ask_diagram_of(&mut self, scope: &str, inside: String, level: Level, levels: Vec<Level>) {
        // the only one there is needn't be chosen
        let environment = self.session().and_then(|s| super::c4::only(&s.model().environments_in_order())).map(|e| e.id.clone());
        let place = t("arch.live", "Live").to_string();
        let d = ArchitectureDialog::NewDiagram { scope: scope.into(), name: inside.clone(), inside, level, levels, environment, place, fresh: true, problem: None };
        self.dialog = Some(Dialog::Architecture(d));
    }

    pub fn ask_new_domain(&mut self) {
        self.settle();
        self.dialog = Some(Dialog::Architecture(ArchitectureDialog::NewDomain { name: String::new(), fresh: true, problem: None }));
    }

    /// Asks before something is deleted from the model, everywhere.
    pub fn ask_delete(&mut self, kind: Kind, id: &str) {
        self.settle();
        let Some(s) = self.session() else { return };
        let m = s.model();
        let name = m.name_of(kind, id);
        let (gone, problem) = match would(m, &[Command::Delete { kind, id: id.into() }], now_ms()) {
            Err(e) => (vec![], Some(e.message)),
            Ok(set) => (consequences(m, &set, &[id.into()], t("arch.goes_changed", "Also changed")), None),
        };
        self.dialog = Some(Dialog::Architecture(ArchitectureDialog::Delete { kind, id: id.into(), name, gone, problem }));
    }

    /// Returns whether it stays open.
    pub(crate) fn architecture_dialog(&mut self, ui: &mut Ui, d: &mut ArchitectureDialog) -> bool {
        let cancel = |ui: &mut Ui| ui.button(t("buttons.cancel", "Cancel")).clicked();
        match d {
            ArchitectureDialog::Plan(a) => self.plan_dialog(ui, a),
            ArchitectureDialog::Give(g) => self.give_dialog(ui, g),
            ArchitectureDialog::Assist(a) => self.assist_dialog(ui, a),
            ArchitectureDialog::Review(r) => self.review_dialog(ui, r),
            ArchitectureDialog::Mend(q) => self.mend_dialog(ui, q),
            ArchitectureDialog::History(d) => self.history_dialog(ui, d),
            ArchitectureDialog::Sharing(d) => self.sharing_dialog(ui, d),
            ArchitectureDialog::Board(d) => self.board_dialog(ui, d),
            ArchitectureDialog::Draft(d) => self.draft_dialog(ui, d),
            ArchitectureDialog::Rules(d) => self.rules_dialog(ui, d),
            ArchitectureDialog::Around { reason, merge, fresh } => self.around_dialog(ui, reason, merge, fresh),
            ArchitectureDialog::Release(d) => self.release_dialog(ui, d),
            ArchitectureDialog::Memory(d) => self.memory_dialog(ui, d),
            ArchitectureDialog::Answer(a) => self.answer_dialog(ui, a),
            ArchitectureDialog::ReleaseHook(d) => self.release_hook_dialog(ui, d),
            ArchitectureDialog::Look(d) => self.look_dialog(ui, d),
            ArchitectureDialog::Clusters(d) => self.cluster_dialog(ui, d),
            ArchitectureDialog::Tile(d) => self.tile_dialog(ui, d),
            ArchitectureDialog::WebPage(d) => self.web_page_dialog(ui, d),
            ArchitectureDialog::Digest(d) => self.digest_dialog(ui, d),
            ArchitectureDialog::Invite(d) => self.invite_dialog(ui, d),
            ArchitectureDialog::Search(q) => self.search_dialog(ui, q),
            ArchitectureDialog::Shapes(s) => self.shapes_dialog(ui, s),
            ArchitectureDialog::Templates(t) => self.templates_dialog(ui, t),
            ArchitectureDialog::DeleteLandscape { problem } => self.delete_landscape_dialog(ui, problem),
            ArchitectureDialog::NewGroup { scope, with, name, fresh, problem } => {
                ui.set_width(340.0);
                ui.heading(t("arch.new_group", "New group"));
                let edit = field(ui, t("arch.name", "Name"), name, Some(fresh));
                let enter = entered(ui, &edit);
                if let Some(p) = problem {
                    ui.colored_label(bad(ui), visual(p));
                }
                ui.add_space(6.0);
                let mut keep = true;
                ui.horizontal(|ui| {
                    if first_button(ui, t("arch.create", "Create"), vec2(90.0, 28.0)).clicked() || enter {
                        let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
                        let order = self.session().map_or(0, |s| s.model().diagram_groups.len()) as f64;
                        let g = DiagramGroup { id: new_id(), name: name.clone(), scope: scope.clone(), order, ..Default::default() };
                        let mut commands = vec![];
                        if let Some(d) = with {
                            let f = super::fields(serde_json::json!({ "group": g.id }));
                            commands.push(Command::Patch { kind: Kind::Diagram, id: d.clone(), fields: f });
                        }
                        commands.insert(0, Command::Put { record: Record::DiagramGroup(Arc::new(g)) });
                        match self.session().and_then(|s| would(s.model(), &commands, now_ms()).err()) {
                            Some(e) => (*problem, *fresh) = (Some(e.message), true),
                            None => {
                                keep = false;
                                self.carry_out(&format!("Add group {name}"), commands);
                            }
                        }
                    }
                    keep &= !cancel(ui);
                });
                keep
            }
            ArchitectureDialog::Details { kind, id, name, description, fresh, problem } => {
                ui.set_width(400.0);
                ui.heading(t("arch.name_and_details", "Name and description"));
                let edit = field(ui, t("arch.name", "Name"), name, Some(fresh));
                let enter = entered(ui, &edit);
                if let Some(d) = description {
                    ui.label(RichText::new(t("arch.description", "Description")).size(12.0));
                    let e = egui::TextEdit::multiline(d).desired_rows(4).desired_width(f32::INFINITY).margin(egui::Margin::symmetric(8, 5));
                    let e = ui.add(e);
                    e.widget_info(|| egui::WidgetInfo::labeled(egui::Role::MultilineTextInput, true, t("arch.description", "Description")));
                }
                if let Some(p) = problem {
                    ui.colored_label(bad(ui), visual(p));
                }
                ui.add_space(6.0);
                let mut keep = true;
                ui.horizontal(|ui| {
                    if first_button(ui, t("buttons.save", "Save"), vec2(90.0, 28.0)).clicked() || enter {
                        let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
                        let mut f = serde_json::json!({ "name": name });
                        if let Some(d) = description {
                            f["description"] = if d.trim().is_empty() { serde_json::Value::Null } else { d.trim().into() };
                        }
                        let commands = vec![Command::Patch { kind: *kind, id: id.clone(), fields: super::fields(f) }];
                        match self.session().and_then(|s| would(s.model(), &commands, now_ms()).err()) {
                            Some(e) => (*problem, *fresh) = (Some(e.message), true),
                            None => {
                                keep = false;
                                self.carry_out(&format!("Edit {name}"), commands);
                            }
                        }
                    }
                    keep &= !cancel(ui);
                });
                keep
            }
            ArchitectureDialog::Knowledge(d) => self.knowledge_dialog(ui, d),
            ArchitectureDialog::NewProject { landscape, domain, diagram, fresh } => {
                ui.set_width(360.0);
                ui.heading(t("arch.new_project", "New architecture project"));
                let about = "A model of your software with diagrams that share it. Change a name on one, and it changes on all.";
                wrapped(ui, &fill_plain("arch.new_project_about", about, &[]), |t| t.weak());
                ui.add_space(2.0);
                let a = field(ui, t("arch.landscape", "Landscape"), landscape, Some(fresh));
                let b = field(ui, t("arch.first_domain", "First domain"), domain, None);
                let c = field(ui, t("arch.first_diagram", "First context diagram"), diagram, None);
                let ready = ![&*landscape, domain, diagram].iter().any(|s| s.trim().is_empty());
                let enter = [a, b, c].iter().any(|e| entered(ui, e));
                ui.add_space(6.0);
                let mut keep = true;
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t("arch.or_else", "Or")).weak());
                    if ui.button(t("arch.see_example", "Start with an example")).clicked() {
                        self.ask_template();
                    }
                    if ui.button(t("arch.import_model", "Import a model…")).clicked() && ready {
                        self.new_project(landscape.trim(), domain.trim(), diagram.trim());
                        self.ask_import();
                        keep = false;
                    }
                    if ui.button(t("arch.open_existing", "Open a file…")).clicked() {
                        self.ask = Some(crate::app::Ask::Open);
                        keep = false;
                    }
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let ok = ui.add_enabled_ui(ready, |ui| first_button(ui, t("arch.create", "Create"), vec2(90.0, 28.0)).clicked()).inner;
                    if (ok || enter) && ready {
                        self.new_project(landscape.trim(), domain.trim(), diagram.trim());
                        keep = false;
                    }
                    keep &= !cancel(ui);
                });
                keep
            }
            ArchitectureDialog::NewEnvironment(n) => self.environment_dialog(ui, n),
            ArchitectureDialog::NewInstance { of, environment, node } => self.instance_dialog(ui, of, environment, node),
            ArchitectureDialog::Source { of, path, line, fresh } => self.source_dialog(ui, of, path, line, fresh),
            ArchitectureDialog::NewDiagram { scope, inside, level, levels, environment, place, name, fresh, problem } => {
                ui.set_width(360.0);
                ui.heading(fill("arch.new_diagram_in", "New diagram of {name}", &[("name", inside)]));
                if levels.len() > 1 {
                    let all: Vec<(Level, String)> = levels.iter().map(|l| (*l, level_word(*l).to_string())).collect();
                    super::inspector::head(ui, t("arch.kind_of_diagram", "Kind of diagram"));
                    if let Some(l) = super::inspector::pick(ui, "level", t("arch.kind_of_diagram", "Kind of diagram"), level, &all) {
                        (*level, *problem) = (l, None);
                    }
                } else {
                    ui.label(RichText::new(level_word(*level)).weak());
                }
                if *level == Level::Deployment {
                    let all = self.session().map(|s| s.model().environments_in_order()).unwrap_or_default();
                    if all.is_empty() {
                        field(ui, t("arch.new_environment", "New environment"), place, None);
                    } else {
                        let mut list: Vec<(Option<Id>, String)> = all.iter().map(|e| (Some(e.id.clone()), visual(&e.name))).collect();
                        if environment.is_none() {
                            list.insert(0, (None, t("arch.choose_one", "Choose one").into()));
                        }
                        super::inspector::head(ui, t("arch.environment", "Environment"));
                        if let Some(e) = super::inspector::pick(ui, "environment", t("arch.environment", "Environment"), environment, &list) {
                            (*environment, *problem) = (e, None);
                        }
                    }
                }
                let edit = field(ui, t("arch.name", "Name"), name, Some(fresh));
                if let Some(p) = problem {
                    ui.colored_label(bad(ui), visual(p));
                }
                let enter = entered(ui, &edit);
                ui.add_space(6.0);
                let mut keep = true;
                ui.horizontal(|ui| {
                    if first_button(ui, t("arch.create", "Create"), vec2(90.0, 28.0)).clicked() || enter {
                        let (id, time) = (new_id(), now_ms());
                        let order = self.session().map_or(0.0, |s| {
                            let of = s.graph().diagrams(scope).iter().map(|d| s.model().diagrams[d].order + 1.0);
                            of.fold(0.0, f64::max)
                        });
                        let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
                        let label = format!("Add diagram {name}");
                        let mut commands = vec![];
                        let shows = if *level != Level::Deployment {
                            None
                        } else if self.session().is_some_and(|s| s.model().environments.is_empty()) {
                            let (e, c) = self.environment_made(&place.split_whitespace().collect::<Vec<_>>().join(" "));
                            commands.push(c);
                            Some(e)
                        } else {
                            environment.clone()
                        };
                        let d = Diagram { id: id.clone(), name, level: *level, scope: scope.clone(), environment: shows, order, created: time, updated: time, ..Default::default() };
                        commands.push(Command::Put { record: Record::Diagram(Arc::new(d)) });
                        match self.session().and_then(|s| would(s.model(), &commands, time).err()) {
                            Some(e) => (*problem, *fresh) = (Some(e.message), true),
                            None => {
                                keep = false;
                                if self.carry_out(&label, commands) {
                                    self.show_diagram(&id);
                                }
                            }
                        }
                    }
                    keep &= !cancel(ui);
                });
                keep
            }
            ArchitectureDialog::NewDomain { name, fresh, problem } => {
                ui.set_width(340.0);
                ui.heading(t("arch.new_domain", "New domain"));
                let edit = field(ui, t("arch.name", "Name"), name, Some(fresh));
                if let Some(p) = problem {
                    ui.colored_label(bad(ui), visual(p));
                }
                let enter = entered(ui, &edit);
                ui.add_space(6.0);
                let mut keep = true;
                ui.horizontal(|ui| {
                    if first_button(ui, t("arch.create", "Create"), vec2(90.0, 28.0)).clicked() || enter {
                        let order = self.session().map_or(0.0, |s| s.model().domains.values().map(|d| d.order + 1.0).fold(0.0, f64::max));
                        let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
                        let commands: Vec<_> = domain_records(&new_id(), &new_id(), &name, order).map(|record| Command::Put { record }).into();
                        match self.session().and_then(|s| would(s.model(), &commands, now_ms()).err()) {
                            Some(e) => (*problem, *fresh) = (Some(e.message), true),
                            None => {
                                keep = false;
                                self.carry_out(&format!("Add domain {name}"), commands);
                            }
                        }
                    }
                    keep &= !cancel(ui);
                });
                keep
            }
            ArchitectureDialog::Delete { kind, id, name, gone, problem } => {
                ui.set_width(400.0);
                ui.heading(t("arch.delete_for_good", "Delete from the model?"));
                match problem {
                    Some(p) => {
                        wrapped(ui, &fill_plain("arch.cant_delete", "“{name}” can't be deleted.", &[("name", name)]), |t| t);
                        ui.colored_label(bad(ui), visual(p));
                    }
                    None if *kind == Kind::Domain => {
                        wrapped(ui, &fill_plain("arch.delete_domain", "The domain “{name}” is deleted with all that's in it.", &[("name", name)]), |t| t);
                        consequence_list(ui, gone);
                    }
                    None if *kind == Kind::Environment => {
                        wrapped(ui, &fill_plain("arch.delete_environment", "The environment “{name}” is deleted with all its nodes and what runs on them. The apps themselves stay.", &[("name", name)]), |t| t);
                        consequence_list(ui, gone);
                    }
                    None if *kind == Kind::DiagramGroup || *kind == Kind::Diagram => {
                        wrapped(ui, &fill_plain("arch.delete_this", "“{name}” is deleted. The objects on it stay in the model.", &[("name", name)]), |t| t);
                        consequence_list(ui, gone);
                    }
                    None => {
                        let en = "“{name}” is deleted from every diagram. To only take it off this one, use Remove from diagram.";
                        wrapped(ui, &fill_plain("arch.delete_about", en, &[("name", name)]), |t| t);
                        consequence_list(ui, gone);
                    }
                }
                ui.add_space(6.0);
                let mut keep = true;
                ui.horizontal(|ui| {
                    if problem.is_none() {
                        let b = egui::Button::new(RichText::new(t("arch.delete_everywhere", "Delete everywhere")).color(egui::Color32::WHITE)).fill(BAD);
                        if ui.add(b).clicked() {
                            keep = false;
                            self.carry_out_asking(&format!("Delete {name}"), vec![Command::Delete { kind: *kind, id: id.clone() }]);
                        }
                    }
                    keep &= !cancel(ui);
                });
                keep
            }
        }
    }
}
