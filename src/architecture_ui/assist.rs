//! Asks an AI service about parts of a model. What would be sent is shown first, and what comes back only changes something
//! once the user takes it over, one thing at a time.

use super::review::{Review, Taken};
use super::{App, ArchitectureDialog};
use crate::ai::{self, Access, Question, Said, Service};
use crate::app::{Ask, Dialog, Page as Preferences};
use crate::architecture::context::{
    About, Context, Doubt, Explanation, MOST_ABOUT, Missing, Suggestion, context, explain_system, explain_text, field_of, missing, read_explanation,
    read_suggestions, suggest_system, suggest_text, taken_over,
};
use crate::architecture::proposal::{Choice, PICTURE_SYSTEM, PICTURE_TEXT, Proposal, read_picture};
use crate::architecture::{Id, Kind, Model, Showing, search::Target};
use crate::icons;
use crate::lang::{fill, fill_plain, plain, t, visual};
use crate::ui::{bad, accent, first_button, icon_button, item, wrapped};
use egui::{Frame, RichText, ScrollArea, Ui, vec2};
use std::collections::{BTreeSet, HashMap};
use std::sync::mpsc::Receiver;

const WIDTH: f32 = 640.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    Explain,
    Suggest,
    Picture,
}

/// What's kept of AI for all projects, as long as the app is open.
#[derive(Default)]
pub struct Assist {
    /// What an AI app did last to each project, by its key: the number of the session, the revision after that, and who it was.
    pub(crate) agents: HashMap<u64, (u64, u64, String)>,
    /// What AI apps proposed and nobody has decided on.
    pub(super) proposals: Vec<Waiting>,
    /// The last explanation, to come back to after following it to something.
    last: Option<Asking>,
}

/// A proposal that waits for the user.
pub(super) struct Waiting {
    pub id: u64,
    pub project: u64,
    pub who: String,
    pub proposal: Proposal,
    /// What the user decided so far.
    pub choices: Vec<Choice>,
}

/// One text that's suggested.
#[derive(Clone, Debug)]
pub struct Row {
    pub suggestion: Suggestion,
    pub left: bool,
    pub problem: Option<String>,
}

pub enum Outcome {
    Explained(Explanation, Vec<(Id, Vec<Missing>)>),
    /// With how many of them weren't of use.
    Suggested(Vec<Row>, usize),
}

/// The service, the address and the model that something is made for.
type To = (Service, String, String);

/// A question to a service, from its preview to what came of it.
pub struct Asking {
    pub purpose: Purpose,
    project: u64,
    about: About,
    picture: Option<Taken>,
    /// What's sent, for this session and state of the project and these domains left out.
    made: Option<((u64, u64), BTreeSet<Id>, Context)>,
    /// What the preview has of it, and for whom that was made. A picture is too large to do that for every frame.
    shown: Option<(Option<To>, Vec<String>)>,
    waiting: Option<Receiver<Result<String, String>>>,
    pub outcome: Option<Outcome>,
    pub problem: Option<String>,
}

impl Asking {
    fn question(&self) -> Option<Question> {
        let (system, text) = match self.purpose {
            Purpose::Picture => (PICTURE_SYSTEM.into(), PICTURE_TEXT.into()),
            Purpose::Explain => (explain_system(), explain_text(&self.made.as_ref()?.2)),
            Purpose::Suggest => (suggest_system(), suggest_text(&self.made.as_ref()?.2)),
        };
        let picture = self.picture.as_ref().map(|p| p.picture.clone());
        Some(Question { system, said: vec![Said { by_user: true, text }], picture })
    }

    pub fn is_waiting(&self) -> bool {
        self.waiting.is_some()
    }
}

/// The commands for these, with their names.
type Assisting = (fn() -> &'static str, fn(&mut App, &egui::Context));
pub(crate) const ASSISTS: [Assisting; 4] = [
    (|| t("arch.explain_selected", "Explain what's selected"), |a, _| a.assist_selected(Purpose::Explain)),
    (|| t("arch.suggest_selected", "Suggest texts for what's selected"), |a, _| a.assist_selected(Purpose::Suggest)),
    (|| t("arch.last_explanation", "Back to the last explanation"), |a, _| a.last_explanation()),
    (|| t("arch.read_picture", "Read a picture of a domain map…"), |a, _| a.ask_picture()),
];

fn missing_word(m: Missing) -> &'static str {
    match m {
        Missing::Description => t("arch.unknown_description", "What it does isn't described"),
        Missing::Owner => t("arch.unknown_owner", "No team owns it"),
        Missing::Technology => t("arch.unknown_technology", "What it's made with isn't said"),
        Missing::Connection => t("arch.unknown_connection", "It isn't connected with anything"),
    }
}

fn target(kind: Kind, id: &Id) -> Option<Target> {
    Some(match kind {
        Kind::Object => Target::Object(id.clone()),
        Kind::Connection => Target::Connection(id.clone()),
        Kind::Diagram => Target::Diagram(id.clone()),
        Kind::Flow => Target::Flow(id.clone()),
        Kind::Decision => Target::Decision(id.clone()),
        _ => return None,
    })
}

/// A record as the user knows it.
fn title(m: &Model, kind: Kind, id: &Id) -> String {
    match kind {
        Kind::Connection => super::connection_name(m, id),
        _ => m.name_of(kind, id),
    }
}

impl App {
    /// Asks about the objects and connections that are selected, or about the diagram if nothing is.
    pub fn assist_selected(&mut self, purpose: Purpose) {
        self.settle();
        let (objects, connections) = if self.page().is_some() { self.chosen_row().map(|r| self.of_row(r)).unwrap_or_default() } else { self.selected_parts() };
        let diagram = self.diagram().filter(|_| objects.is_empty() && connections.is_empty() && self.page().is_none()).map(|d| d.id.clone());
        self.ask_assist(purpose, About { objects, connections, diagram });
    }

    fn of_row(&self, id: Id) -> (Vec<Id>, Vec<Id>) {
        let is = |f: fn(&Model, &Id) -> bool| self.session().is_some_and(|s| f(s.model(), &id));
        if is(|m, i| m.objects.contains_key(i)) {
            (vec![id], vec![])
        } else if is(|m, i| m.connections.contains_key(i)) {
            (vec![], vec![id])
        } else {
            Default::default()
        }
    }

    pub fn ask_assist(&mut self, purpose: Purpose, about: About) {
        self.settle();
        if purpose == Purpose::Suggest && self.cant_take_over() {
            return;
        }
        let Some(project) = self.arch.as_ref().map(|v| v.project) else { return };
        if self.session().is_none_or(|s| about.records(s.model()).is_empty()) {
            return self.tell(t("arch.assist_nothing", "Select objects or connections first, or open a diagram"));
        }
        self.open_asking(Asking { purpose, project, about, picture: None, made: None, shown: None, waiting: None, outcome: None, problem: None });
    }

    /// Whether nothing could be changed with an answer, as a version is shown. That's said before anything is sent.
    fn cant_take_over(&mut self) -> bool {
        let locked = self.session().is_some_and(|s| s.is_read_only());
        if locked {
            self.tell(t("arch.only_looking", "This can only be looked at. Go back to now to change something."));
        }
        locked
    }

    fn open_asking(&mut self, a: Asking) {
        self.dialog = Some(Dialog::Architecture(ArchitectureDialog::Assist(Box::new(a))));
    }

    /// Asks for a picture to be read. If that's off, it says so instead.
    pub fn ask_picture(&mut self) {
        self.settle();
        if self.cant_take_over() {
            return;
        }
        let s = &self.prefs.architecture_ai;
        if s.on && s.pictures {
            self.ask = Some(Ask::ReadPicture);
        } else {
            let project = self.arch.as_ref().map_or(0, |v| v.project);
            self.open_asking(Asking { purpose: Purpose::Picture, project, about: About::default(), picture: None, made: None, shown: None, waiting: None, outcome: None, problem: None });
        }
    }

    /// Shows a picture as it would be sent.
    pub fn read_picture_file(&mut self, path: &std::path::Path) {
        let Some(project) = self.arch.as_ref().map(|v| v.project) else { return };
        match Taken::read(path) {
            Ok(p) => self.open_asking(Asking { purpose: Purpose::Picture, project, about: About::default(), picture: Some(p), made: None, shown: None, waiting: None, outcome: None, problem: None }),
            Err(e) => self.tell(e),
        }
    }

    pub fn last_explanation(&mut self) {
        let front = self.arch.as_ref().map(|v| v.project);
        match self.architecture.assist.last.take() {
            Some(a) if Some(a.project) == front => self.open_asking(a),
            other => {
                self.architecture.assist.last = other;
                self.tell(t("arch.no_explanation", "There's no explanation yet"));
            }
        }
    }

    // ----------------------------------------------------------------- places

    /// The buttons at the side, for what's selected.
    pub(super) fn assist_buttons(&mut self, ui: &mut Ui) {
        if !self.prefs.architecture_ai.on || !self.inspects() {
            return;
        }
        ui.horizontal(|ui| {
            if ui.button(RichText::new(t("arch.explain", "Explain…")).size(13.0)).clicked() {
                self.assist_selected(Purpose::Explain);
            }
            if !self.view && ui.button(RichText::new(t("arch.suggest", "Suggest texts…")).size(13.0)).clicked() {
                self.assist_selected(Purpose::Suggest);
            }
        });
        ui.add_space(2.0);
    }

    /// The same in the menu of a diagram.
    pub(super) fn assist_entries(&mut self, ui: &mut Ui, diagram: &str) {
        if !self.prefs.architecture_ai.on {
            return;
        }
        let about = || About { diagram: Some(diagram.into()), ..Default::default() };
        if item(ui, t("arch.explain_diagram", "Explain this diagram…"), "") {
            self.ask_assist(Purpose::Explain, about());
        }
        if item(ui, t("arch.describe_diagram", "Suggest a description…"), "") {
            self.ask_assist(Purpose::Suggest, about());
        }
    }

    pub(super) fn picture_entry(&mut self, ui: &mut Ui) {
        if self.prefs.architecture_ai.pictures && self.prefs.architecture_ai.on && !self.view && item(ui, t("arch.read_picture", "Read a picture of a domain map…"), "") {
            self.ask_picture();
        }
    }

    /// What waits for the user, at the top of the model at the side.
    pub(super) fn assist_waiting(&mut self, ui: &mut Ui) {
        let Some(project) = self.arch.as_ref().map(|v| v.project) else { return };
        let n = self.architecture.assist.proposals.iter().filter(|w| w.project == project).count();
        if n > 0 {
            let text = fill("arch.look_at_suggested", "Look at what's suggested ({count})", &[("count", &n.to_string())]);
            if ui.add_sized(vec2(ui.available_width(), 26.0), egui::Button::new(RichText::new(text).size(13.0)).fill(ui.visuals().selection.bg_fill)).clicked() {
                self.open_proposal(project);
            }
        }
        if self.architecture.assist.last.as_ref().is_some_and(|a| a.project == project) {
            ui.horizontal(|ui| {
                let width = ui.available_width() - 30.0;
                let b = egui::Button::new(RichText::new(t("arch.back_to_explanation", "Back to the explanation")).size(13.0));
                if ui.add_sized(vec2(width, 26.0), b).clicked() {
                    self.last_explanation();
                }
                if icon_button(ui, icons::CLOSE, t("arch.forget_explanation", "Forget the explanation"), false, true, 26.0, "").clicked() {
                    self.architecture.assist.last = None;
                }
            });
        }
    }

    // ----------------------------------------------------------------- dialog

    fn assist_heading(p: Purpose) -> &'static str {
        match p {
            Purpose::Explain => t("arch.explain_title", "Explain"),
            Purpose::Suggest => t("arch.suggest_title", "Suggest texts"),
            Purpose::Picture => t("arch.picture_title", "Read a picture"),
        }
    }

    /// Returns whether it stays open.
    pub(super) fn assist_dialog(&mut self, ui: &mut Ui, a: &mut Asking) -> bool {
        ui.set_width(WIDTH);
        ui.heading(Self::assist_heading(a.purpose));
        let front = self.arch.as_ref().map(|v| v.project);
        if front != Some(a.project) {
            return false;
        }
        if !self.prefs.architecture_ai.on || a.purpose == Purpose::Picture && !self.prefs.architecture_ai.pictures {
            return self.assist_is_off(ui, a);
        }
        if let Some(answer) = a.waiting.as_ref().and_then(|r| r.try_recv().ok()) {
            a.waiting = None;
            if self.hear_answer(a, answer) {
                return false;
            }
        }
        let (keep, go_on) = match a.outcome {
            Some(Outcome::Explained(..)) => self.explained(ui, a),
            Some(Outcome::Suggested(..)) => (self.suggested(ui, a), true),
            None => (self.assist_preview(ui, a), true),
        };
        if !go_on {
            // kept to come back to
            let empty = Asking { purpose: a.purpose, project: a.project, about: About::default(), picture: None, made: None, shown: None, waiting: None, outcome: None, problem: None };
            self.architecture.assist.last = Some(std::mem::replace(a, empty));
        }
        keep
    }

    fn assist_is_off(&mut self, ui: &mut Ui, a: &Asking) -> bool {
        let s = if self.prefs.architecture_ai.on && a.purpose == Purpose::Picture {
            plain("arch.pictures_off", "Reading pictures is off. Nothing was sent.")
        } else {
            plain("arch.ai_off", "AI is off for architecture projects. Nothing was sent.")
        };
        wrapped(ui, s, |t| t);
        wrapped(ui, plain("arch.ai_off_about", "You can turn it on in the preferences, and choose there who's asked: a service, or a model on this computer."), |t| t.size(12.0).weak());
        ui.add_space(8.0);
        self.preferences_or_close(ui)
    }

    fn preferences_or_close(&mut self, ui: &mut Ui) -> bool {
        let mut keep = true;
        ui.horizontal(|ui| {
            if first_button(ui, t("labels.preferences", "Preferences"), vec2(110.0, 28.0)).clicked() {
                self.open_preferences(&ui.ctx().clone(), Preferences::Ai);
                keep = false;
            }
            keep &= !ui.button(t("buttons.close", "Close")).clicked();
        });
        keep
    }

    /// Makes what would be sent, if something changed since.
    fn make_context(&mut self, a: &mut Asking) {
        if a.purpose == Purpose::Picture {
            return;
        }
        let Some(s) = self.session() else { return };
        let withheld = self.prefs.architecture_ai.withheld(&s.project().id);
        if a.made.as_ref().is_none_or(|m| m.0 != (s.number(), s.state()) || m.1 != withheld) {
            let c = context(s.model(), s.graph(), &a.about, &withheld);
            (a.made, a.shown) = (Some(((s.number(), s.state()), withheld, c)), None);
        }
    }

    fn assist_preview(&mut self, ui: &mut Ui, a: &mut Asking) -> bool {
        self.make_context(a);
        let access = self.prefs.architecture_ai.access(&self.prefs.ai).and_then(|x| self.ai_may(a.project, Some(&x.model)).map(|()| x));
        let waiting = a.waiting.is_some();
        let nothing = a.purpose != Purpose::Picture && a.made.as_ref().is_none_or(|m| m.2.about.is_empty());
        if let Ok(to) = &access {
            let who = if self.prefs.architecture_ai.local { t("arch.this_computer", "a model on this computer") } else { to.service.name() };
            let s = fill_plain("arch.goes_to", "This goes to {service} at {address}, model {model}, and nothing else:", &[("service", who), ("address", &to.address), ("model", &to.model)]);
            wrapped(ui, &s, |t| t);
        }
        self.domains_to_send(ui, a, waiting);
        let to = access.as_ref().ok().map(|a| (a.service, a.address.clone(), a.model.clone()));
        if a.shown.as_ref().is_none_or(|s| s.0 != to) {
            // made of what's sent, so that it can't be something else
            let texts = match (&access, a.question()) {
                (Ok(to), Some(q)) => ai::texts_of(&ai::request(to, &q)),
                (Err(_), Some(q)) => std::iter::once(q.system).chain(q.said.into_iter().map(|s| s.text)).collect(),
                _ => vec![],
            };
            a.shown = Some((to, texts));
        }
        let texts = a.shown.as_ref().map(|s| s.1.clone()).unwrap_or_default();
        self.what_goes_out(ui, a, &texts);
        let total = a.about.objects.len() + a.about.connections.len();
        if total > MOST_ABOUT {
            let s = fill_plain("arch.only_first", "Only the first {count} of what's selected are asked about", &[("count", &MOST_ABOUT.to_string())]);
            wrapped(ui, &s, |t| t.size(12.0).weak());
        }
        if nothing {
            ui.label(RichText::new(t("arch.all_withheld", "All of it is in domains that are left out")).color(bad(ui)));
        }
        let trouble = access.as_ref().err().or(a.problem.as_ref());
        if let Some(e) = trouble.filter(|_| !waiting) {
            let red = bad(ui);
            wrapped(ui, e, |t| t.color(red));
        }
        ui.add_space(6.0);
        let mut keep = true;
        ui.horizontal(|ui| {
            if waiting {
                ui.spinner();
                ui.label(t("arch.waiting", "Waiting for the answer…"));
            } else {
                let again = a.problem.is_some();
                let label = if again { t("chat.retry", "Retry") } else { t("arch.send", "Send") };
                let ready = access.is_ok() && !nothing;
                if ui.add_enabled_ui(ready, |ui| first_button(ui, label, vec2(100.0, 28.0)).clicked()).inner
                    && let (Ok(to), Some(q)) = (access.clone(), a.question())
                {
                    self.send(ui.ctx(), a, to, q);
                }
                if access.is_err() && ui.button(t("labels.preferences", "Preferences")).clicked() {
                    self.open_preferences(&ui.ctx().clone(), Preferences::Ai);
                    keep = false;
                }
            }
            keep &= !ui.button(t("buttons.cancel", "Cancel")).clicked();
        });
        keep
    }

    fn send(&mut self, ctx: &egui::Context, a: &mut Asking, to: Access, q: Question) {
        a.problem = None;
        // a server is asked once more, right before anything goes out
        let there = self.shared().map(|x| (x.account.clone(), x.landscape.clone()));
        a.waiting = Some(crate::shared::asking(ctx, move || async move {
            if let Some((account, landscape)) = there {
                super::sharing::ask_whether_ai_may(&account, &landscape, &to.model).await?;
            }
            ai::asked(&to, &q).await
        }));
    }

    /// The domains that it touches, each of which can be left out.
    fn domains_to_send(&mut self, ui: &mut Ui, a: &Asking, waiting: bool) {
        let (Some((_, _, c)), Some(s)) = (&a.made, self.session()) else { return };
        let (project, m) = (s.project().id.clone(), s.model().clone());
        if m.domains.len() < 2 {
            return;
        }
        let mut change = None;
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(t("arch.send_domains", "From the domains")).size(13.0));
            for (d, out) in &c.domains {
                let mut on = !out;
                let name = visual(&m.name_of(Kind::Domain, d));
                if ui.add_enabled(!waiting, egui::Checkbox::new(&mut on, name)).changed() {
                    change = Some((d.clone(), !on));
                }
            }
        });
        if let Some((d, out)) = change {
            self.prefs.architecture_ai.withhold(&project, &d, out);
            self.save_preferences();
        }
    }

    fn what_goes_out(&mut self, ui: &mut Ui, a: &mut Asking, texts: &[String]) {
        if let Some(p) = &mut a.picture {
            p.show(ui, vec2(WIDTH, 230.0));
        }
        Frame::new().fill(ui.visuals().extreme_bg_color).corner_radius(6).inner_margin(8).show(ui, |ui| {
            ui.set_width(WIDTH - 16.0);
            let told = |ui: &mut Ui, s: &str| ui.add(egui::Label::new(RichText::new(visual(s)).monospace().size(11.5)).selectable(true).wrap());
            let height = if a.picture.is_some() { 90.0 } else { 300.0 };
            ScrollArea::vertical().id_salt("goes out").max_height(height).auto_shrink([false, true]).show(ui, |ui| {
                if let [system, rest @ ..] = texts {
                    for s in rest {
                        told(ui, s);
                    }
                    egui::CollapsingHeader::new(RichText::new(t("arch.what_its_told", "What it's told to do")).size(12.0)).id_salt("told").show(ui, |ui| told(ui, system));
                }
            });
        });
        let about = plain("arch.redacted", "Mail addresses, paths on this computer and links with a key were taken out. Look through the rest: names can be private too.");
        if a.picture.is_none() {
            wrapped(ui, about, |t| t.size(12.0).weak());
        }
    }

    /// Makes something of an answer. Tells whether another window takes over.
    fn hear_answer(&mut self, a: &mut Asking, answer: Result<String, String>) -> bool {
        let text = match answer {
            Ok(t) => t,
            Err(e) => {
                a.problem = Some(e);
                return false;
            }
        };
        let useless = || Some(plain("arch.useless_answer", "The answer can't be used. Try again, or choose another model.").to_string());
        let Some(s) = self.session() else { return false };
        match (a.purpose, &a.made) {
            (Purpose::Picture, _) => {
                let name = a.picture.as_ref().map(|p| p.name.clone()).unwrap_or_default();
                match read_picture(&name, &text) {
                    Some(p) => {
                        let r = Review::of_picture(a.project, p, a.picture.take());
                        self.dialog = Some(Dialog::Architecture(ArchitectureDialog::Review(Box::new(r))));
                        return true;
                    }
                    None => a.problem = useless(),
                }
            }
            (Purpose::Explain, Some((_, _, c))) => match read_explanation(s.model(), c, &text) {
                Some(e) => a.outcome = Some(Outcome::Explained(e, missing(s.model(), s.graph(), c))),
                None => a.problem = useless(),
            },
            (Purpose::Suggest, Some((_, _, c))) => match read_suggestions(s.model(), c, &text) {
                Some((l, lost)) => a.outcome = Some(Outcome::Suggested(l.into_iter().map(|suggestion| Row { suggestion, left: false, problem: None }).collect(), lost)),
                None => a.problem = useless(),
            },
            _ => {}
        }
        false
    }

    /// Gives whether it stays open, and whether it's over then.
    fn explained(&mut self, ui: &mut Ui, a: &Asking) -> (bool, bool) {
        let Some(m) = self.session().map(|s| s.model().clone()) else { return (false, true) };
        let Some(Outcome::Explained(e, gaps)) = &a.outcome else { return (false, true) };
        wrapped(ui, plain("arch.explained_about", "An AI wrote this. Each statement leads to what it was told from."), |t| t.size(12.0).weak());
        let mut go = None;
        ScrollArea::vertical().max_height(420.0).auto_shrink([false, true]).show(ui, |ui| {
            for s in &e.statements {
                ui.add_space(4.0);
                wrapped(ui, &visual(&s.text), |t| t);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(4.0, 3.0);
                    for (kind, id) in s.cites.iter().filter(|c| m.get(c.0, &c.1).is_some()) {
                        let name = visual(&title(&m, *kind, id));
                        let small = RichText::new(name).size(11.5);
                        match target(*kind, id) {
                            Some(t) => {
                                if ui.add(egui::Button::new(small).small()).clicked() {
                                    go = Some(t);
                                }
                            }
                            None => drop(ui.label(small.weak())),
                        }
                    }
                    let doubt = match s.doubt {
                        // that's told below
                        Some(Doubt::NoSource) if s.wrong > 0 => None,
                        Some(Doubt::NoSource) => Some(t("arch.no_basis", "Nothing in the model is given for this")),
                        Some(Doubt::NotConnected) => Some(t("arch.not_connected", "The model doesn't connect these")),
                        None => None,
                    };
                    if let Some(d) = doubt {
                        ui.label(RichText::new(d).size(11.5).color(bad(ui)));
                    }
                    if s.wrong > 0 {
                        let w = fill("arch.wrong_sources", "Refers to something it wasn't told of: {count}", &[("count", &s.wrong.to_string())]);
                        ui.label(RichText::new(w).size(11.5).color(bad(ui)));
                    }
                });
            }
            if !e.unknown.is_empty() || !gaps.is_empty() {
                ui.add_space(8.0);
                ui.label(RichText::new(t("arch.not_known", "Not known")).strong().size(13.0));
                for (id, l) in gaps {
                    let l: Vec<&str> = l.iter().map(|m| missing_word(*m)).collect();
                    ui.label(RichText::new(format!("·  {}: {}", visual(&m.name_of(Kind::Object, id)), l.join(". "))).size(13.0));
                }
                for u in &e.unknown {
                    ui.label(RichText::new(format!("·  {}", visual(u))).size(13.0).weak());
                }
            }
        });
        ui.add_space(6.0);
        let mut keep = true;
        ui.horizontal(|ui| {
            keep = !first_button(ui, t("buttons.close", "Close"), vec2(90.0, 28.0)).clicked();
            if ui.button(t("labels.copy", "Copy")).clicked() {
                let text: Vec<&str> = e.statements.iter().map(|s| s.text.as_str()).collect();
                ui.ctx().copy_text(text.join("\n\n"));
            }
        });
        match go {
            Some(t) => {
                self.go_to(&t, false);
                (false, false)
            }
            None => (keep, true),
        }
    }

    /// One suggestion after the other, each with what's there now.
    fn suggested(&mut self, ui: &mut Ui, a: &mut Asking) -> bool {
        let Some(m) = self.session().map(|s| s.model().clone()) else { return false };
        let Some(Outcome::Suggested(rows, lost)) = &mut a.outcome else { return false };
        wrapped(ui, plain("arch.suggested_about", "Nothing is changed until you take a text over. You can change it first. Each is one step to undo."), |t| t.size(12.0).weak());
        if rows.is_empty() {
            ui.add_space(6.0);
            wrapped(ui, plain("arch.no_suggestions", "There's nothing to suggest. What's known of it may be too little to go by."), |t| t);
        }
        let mut take = None;
        ScrollArea::vertical().max_height(430.0).auto_shrink([false, true]).show(ui, |ui| {
            for (i, r) in rows.iter_mut().enumerate() {
                let s = &mut r.suggestion;
                let Some(now) = field_of(&m, s.kind, &s.id, s.field) else { continue };
                let what = if s.field == "caption" { t("arch.caption", "Caption") } else { t("arch.description", "Description") };
                let name = title(&m, s.kind, &s.id);
                let done = now == s.text && !now.is_empty();
                ui.push_id(i, |ui| {
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.add(egui::Label::new(RichText::new(visual(&name)).strong()).truncate());
                        ui.label(RichText::new(what).weak());
                    });
                    if !done && !now.is_empty() {
                        let was = fill_plain("arch.now_is", "Now: {text}", &[("text", &now)]);
                        wrapped(ui, &was, |t| t.size(12.0).weak());
                    } else if !done {
                        ui.label(RichText::new(t("arch.now_empty", "There's nothing yet")).size(12.0).weak());
                    }
                    let label = fill_plain("arch.suggestion_for", "{field} suggested for {name}", &[("field", what), ("name", &name)]);
                    let rows = if s.field == "caption" { 1 } else { 3 };
                    let edit = egui::TextEdit::multiline(&mut s.text).desired_rows(rows).desired_width(f32::INFINITY).margin(egui::Margin::symmetric(6, 4));
                    let e = ui.add_enabled(!done && !r.left, edit);
                    e.widget_info(|| egui::WidgetInfo::labeled(egui::Role::MultilineTextInput, true, &label));
                    if let Some(p) = &r.problem {
                        ui.colored_label(bad(ui), visual(p));
                    }
                    ui.horizontal(|ui| {
                        ui.set_min_height(26.0);
                        let named = |b: egui::Response, what: &str| {
                            b.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("{what}: {label}")));
                            b.clicked()
                        };
                        if done {
                            let (r, _) = ui.allocate_exact_size(vec2(16.0, 16.0), egui::Sense::hover());
                            icons::paint(ui.painter(), r.shrink(1.0), icons::TICK, accent(ui.visuals().dark_mode), 1.6);
                            ui.label(RichText::new(t("arch.taken_over", "Taken over")).size(12.0));
                        } else if r.left {
                            ui.label(RichText::new(t("arch.left_out", "Left as it was")).size(12.0).weak());
                            r.left = !ui.small_button(t("arch.reconsider", "Look at it again")).clicked();
                        } else {
                            if named(ui.button(t("arch.take_over", "Take it over")), t("arch.take_over", "Take it over")) {
                                take = Some(i);
                            }
                            r.left = named(ui.button(t("arch.leave_it", "Leave it")), t("arch.leave_it", "Leave it"));
                        }
                    });
                });
                ui.separator();
            }
        });
        if *lost > 0 {
            let s = fill_plain("arch.lost_suggestions", "Passed over, as nobody asked for them: {count}", &[("count", &lost.to_string())]);
            wrapped(ui, &s, |t| t.size(12.0).weak());
        }
        if let Some(i) = take {
            let r = &mut rows[i];
            let s = &r.suggestion;
            let label = format!("Describe {}", title(&m, s.kind, &s.id));
            let c = vec![taken_over(s)];
            r.problem = crate::architecture::would(&m, &c, crate::model::now_ms()).err().map(|e| e.message);
            if r.problem.is_none() && self.carry_out(&label, c) {
                // it's shown as it is in the model now
                let now = self.session().and_then(|x| field_of(x.model(), s.kind, &s.id, s.field));
                r.suggestion.text = now.unwrap_or_default();
            }
        }
        ui.add_space(6.0);
        !first_button(ui, t("buttons.close", "Close"), vec2(90.0, 28.0)).clicked()
    }

    /// Whether the user is typing at the side, in the tree or in the documentation, and hasn't left the field yet.
    pub(crate) fn is_typing_about_model(&self) -> bool {
        let a = &self.architecture;
        self.arch.is_some() && (a.inspector.is_typing() || a.flows.is_typing() || a.navigator.is_typing() || a.writing.is_some() && !self.view)
    }

    pub(crate) fn tells_flow_of(&self, project: u64) -> bool {
        self.is_playing() && self.arch.as_ref().is_some_and(|v| v.project == project) && self.session().is_some_and(|s| *s.showing() == Showing::Current)
    }
}
