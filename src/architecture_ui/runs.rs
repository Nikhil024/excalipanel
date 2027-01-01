//! What runs in a cluster, held against an environment: a part of the page about environments, and rings on deployment diagrams. What was found is beside
//! the model. What's done about it, and what people say about it, are changes of the model like any other.

use super::beside::{Then, What};
use super::dialogs::field;
use super::following::about;
use super::inspector::{Picked, head, pick, pick_from, search_pick};
use super::knowledge::shade;
use super::objects::{count_line, looker, nothing_here, square};
use super::table::{Col, Table, cell, ground, pill};
use super::{App, ArchitectureDialog, Page, kind_icon};
use crate::app::{Ask, Dialog};
use crate::architecture::delivery::{Release, main_environment};
use crate::architecture::runs::{self, Against, As, Difference, Found, Health, Look, Row, SeenBy, Standing, Thing, ThingKind, Tie, against, rings, taken_over};
use crate::architecture::{Command, Graph, Id, Kind, Level, Model, ObjectKind, Showing, Status};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::model::{new_id, now_ms};
use crate::ui::{accent, bad, first_button, icon_button, wrapped};
use egui::{Context, FontId, Pos2, Rect, RichText, Sense, Stroke, Ui, pos2, vec2};
use serde_json::{Map, Value, json};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError};

/// A ring with something in it that turns.
pub(super) const RUNNING: &str = "O10 10 7.5 7.5 M8 6.8 L13.2 10 L8 13.2 Z";
/// How many things a row of the side lists.
const LISTED: usize = 12;

type Kept = (Arc<Graph>, Arc<Vec<Look>>, Arc<Vec<Release>>, Id, Arc<Against>);
type Rings = Arc<HashMap<Id, (Health, Option<(u64, u64)>)>>;

/// Which project it is, and how often that was changed.
type Edition = (u64, u64);
/// Those that `kubectl` knows, and the one that it uses by itself.
type Contexts = (Vec<String>, Option<String>);

#[derive(Default)]
pub struct RunsPage {
    /// Whether it's what the page about environments shows.
    pub on: bool,
    /// The one that's looked at. Without one it's that which people use.
    pub environment: Option<Id>,
    pub only: Option<Standing>,
    pub search: String,
    pub table: Table,
    pub on_diagrams: bool,
    reason: String,
    /// What was typed for something that's to be taken over, and for which thing.
    new: (String, String, Option<Id>, Option<Id>, bool),
    made: Option<Kept>,
    ringed: Option<(Arc<Against>, Rings)>,
    of_file: Option<(Edition, Arc<Vec<Look>>)>,
}

/// Where somebody looks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum From {
    #[default]
    Kubectl,
    Text,
}

/// What's asked before it's looked at what runs.
pub struct LookDialog {
    pub environment: Id,
    pub from: From,
    /// Where `kubectl` is, if it's here.
    at: Option<PathBuf>,
    contexts: Option<Vec<String>>,
    pub context: String,
    pub namespaces: String,
    /// What the cluster is called here.
    pub cluster: String,
    /// What somebody pasted or chose.
    pub text: String,
    knowing: Option<Receiver<Result<Contexts, String>>>,
    looking: Option<Receiver<Result<Found, String>>>,
    sent: bool,
    fresh: bool,
    pub problem: Option<String>,
}

/// Clusters that the server asks.
#[derive(Clone, Debug, Default)]
pub struct ClusterDialog {
    at: At,
    sent: bool,
    problem: Option<String>,
}

#[derive(Clone, Debug, Default)]
enum At {
    #[default]
    List,
    Edit(Box<Form>),
    Delete(Id, String),
}

#[derive(Clone, Debug, Default)]
struct Form {
    id: Option<Id>,
    environment: Id,
    name: String,
    address: String,
    token: String,
    ca: String,
    own_ca: bool,
    namespaces: String,
    minutes: i64,
    fresh: bool,
}

pub(super) fn standing_word(s: Standing) -> &'static str {
    match s {
        Standing::Different => t("arch.k_different", "Different"),
        Standing::OnlyRuns => t("arch.k_only_runs", "Only running"),
        Standing::OnlyModel => t("arch.k_only_model", "Only in the model"),
        Standing::Known => t("arch.k_known", "As in the model"),
        Standing::LeftOut => t("arch.k_left_out", "Left out"),
    }
}

fn standing_color(s: Standing) -> &'static str {
    match s {
        Standing::Different => "#e8590c",
        Standing::OnlyRuns => "#1971c2",
        Standing::OnlyModel => "#9c36b5",
        Standing::Known => "#2f9e44",
        // light enough in the dark as well
        Standing::LeftOut => "#495057",
    }
}

pub(super) fn health_word(h: Health) -> &'static str {
    match h {
        Health::Fine => t("arch.k_fine", "ready"),
        Health::Partly => t("arch.k_partly", "partly ready"),
        Health::Down => t("arch.k_down", "none is ready"),
        Health::Off => t("arch.k_off", "turned off"),
        Health::Unknown => t("arch.k_unknown", "it isn't known how it is"),
    }
}

pub(super) fn health_color(h: Health) -> &'static str {
    match h {
        Health::Fine => "#2f9e44",
        Health::Partly => "#e8590c",
        Health::Down => "#e03131",
        Health::Off | Health::Unknown => "#868e96",
    }
}

fn by_word(b: SeenBy) -> &'static str {
    match b {
        SeenBy::File => t("arch.k_by_file", "from a file"),
        SeenBy::Manifests => t("arch.k_by_manifests", "from manifests"),
        SeenBy::Kubectl => t("arch.k_by_kubectl", "by kubectl"),
        SeenBy::Server => t("arch.k_by_server", "asked by the server"),
        SeenBy::Told => t("arch.k_by_told", "told by the cluster"),
    }
}

/// A ring that's as full as there are ready ones, so that it isn't only the color that says it.
pub(super) fn ring(p: &egui::Painter, at: Pos2, size: f32, h: Health, ready: Option<(u64, u64)>, dark: bool) {
    let color = shade(health_color(h), dark);
    let thick = (size * 0.22).max(1.5);
    let whole = Stroke::new(thick, color.gamma_multiply(0.28));
    p.circle_stroke(at, size, whole);
    let part = match (h, ready) {
        (Health::Down | Health::Off | Health::Unknown, _) => 0.0,
        (_, Some((r, w))) if w > 0 => (r as f32 / w as f32).clamp(0.0, 1.0),
        _ => 1.0,
    };
    let steps = (part * 40.0).round() as usize;
    if steps > 0 {
        let to = |i: usize| { let a = -std::f32::consts::FRAC_PI_2 + std::f32::consts::TAU * i as f32 / 40.0; at + vec2(a.cos(), a.sin()) * size };
        p.add(egui::Shape::line((0..=steps).map(to).collect(), Stroke::new(thick, color)));
    }
    let inner = size * 0.42;
    match h {
        Health::Down => {
            p.line_segment([at - vec2(inner, inner), at + vec2(inner, inner)], Stroke::new(thick * 0.8, color));
            p.line_segment([at - vec2(inner, -inner), at + vec2(inner, -inner)], Stroke::new(thick * 0.8, color));
        }
        Health::Off => drop(p.hline(at.x - inner..=at.x + inner, at.y, Stroke::new(thick * 0.8, color))),
        _ => {}
    }
}

/// How many are ready, as in `2/3`.
fn count_word(r: Option<(u64, u64)>) -> String {
    r.map(|(a, b)| format!("{a}/{b}")).unwrap_or_default()
}

fn difference_word(d: &Difference) -> String {
    match d {
        Difference::NoInstance => t("arch.k_no_instance", "The model has no instance of it here").into(),
        Difference::Count { model, runs } => fill("arch.k_count", "{runs} are to run, and the model says {model}", &[("runs", &runs.to_string()), ("model", &model.to_string())]),
        Difference::Version { released, runs } => fill("arch.k_version", "{runs} runs, and the last release was {released}", &[("runs", runs), ("released", released)]),
    }
}

fn thing_icon(k: ThingKind) -> &'static str {
    match k {
        ThingKind::CronJob => "O10 10 7 7 M10 6 L10 10 L13 12",
        ThingKind::Service | ThingKind::Ingress => icons::ARROW,
        ThingKind::StatefulSet => kind_icon(ObjectKind::Store),
        _ => kind_icon(ObjectKind::App),
    }
}

/// A name for something new by what it's called in the cluster: `order-api` is an Order api.
fn name_from(s: &str) -> String {
    let s = s.replace(['-', '_', '.'], " ");
    let mut c = s.trim().chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

fn split_names(s: &str) -> Vec<String> {
    s.split([',', ' ', '\n']).map(str::trim).filter(|s| !s.is_empty()).map(Into::into).collect()
}

impl App {
    /// All that was found, if it's here yet.
    pub(super) fn looks(&mut self) -> Option<Arc<Vec<Look>>> {
        if self.shared().is_some() {
            let b = self.beside_mut()?;
            if b.looks.is_none() {
                b.want(What::Runs);
            }
            return b.looks.clone();
        }
        let s = self.session()?;
        let at = (s.number(), s.state());
        if let Some((k, l)) = &self.architecture.runs.of_file
            && *k == at
        {
            return Some(l.clone());
        }
        let l = Arc::new(s.project().looks.clone());
        // what's the same as before is, so that nothing is worked out again for it
        let l = self.architecture.runs.of_file.as_ref().filter(|o| *o.1 == *l).map_or(l, |o| o.1.clone());
        self.architecture.runs.of_file = Some((at, l.clone()));
        Some(l)
    }

    /// What was found in an environment held against what's shown, worked out once for each change.
    pub(super) fn runs_against(&mut self, environment: &str) -> Option<Arc<Against>> {
        let (looks, releases) = (self.looks()?, self.releases().unwrap_or_default());
        let s = self.session()?;
        let g = s.graph().clone();
        if let Some((a, b, c, e, x)) = &self.architecture.runs.made
            && Arc::ptr_eq(a, &g) && Arc::ptr_eq(b, &looks) && (Arc::ptr_eq(c, &releases) || c.is_empty() && releases.is_empty()) && e == environment
        {
            return Some(x.clone());
        }
        let x = Arc::new(against(s.model(), environment, &looks, &releases));
        self.architecture.runs.made = Some((g, looks, releases, environment.into(), x.clone()));
        Some(x)
    }

    fn may_look(&self) -> bool {
        match self.shared() {
            Some(_) => self.may("change"),
            None => self.session().is_some_and(|s| *s.showing() == Showing::Current) && !self.view,
        }
    }

    /// The two parts of the page about environments.
    pub(super) fn runs_tabs(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            for (is, name) in [(false, t("arch.k_tab_where", "What's where")), (true, t("arch.k_tab_runs", "What runs"))] {
                let on = self.architecture.runs.on == is;
                let b = ui.selectable_label(on, name);
                b.widget_info(|| egui::WidgetInfo::selected(egui::Role::Tab, true, on, name));
                if b.clicked() {
                    self.architecture.runs.on = is;
                }
            }
        });
        ui.add_space(4.0);
    }

    fn runs_environment(&self, m: &Model) -> Option<Id> {
        self.architecture.runs.environment.clone().filter(|e| m.environments.contains_key(e)).or_else(|| main_environment(m))
    }

    pub(super) fn runs_part(&mut self, ui: &mut Ui) {
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        let Some(e) = self.runs_environment(&m) else {
            ui.label(RichText::new(t("arch.r_no_environment", "Make an environment first, on the page Environments")).weak());
            return;
        };
        if self.shared().is_some() && self.there().is_none() {
            wrapped(ui, t("arch.k_not_there", "This server doesn't keep what runs. A newer one does."), |t| t.weak());
            return;
        }
        let a = self.runs_against(&e);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
            looker(ui, &mut self.architecture.runs.search, t("arch.search_running", "Search what runs..."));
            let places: Vec<(Id, String)> = m.environments_in_order().iter().map(|e| (e.id.clone(), e.name.clone())).collect();
            ui.allocate_ui(vec2(150.0, 24.0), |ui| {
                if let Some(x) = pick(ui, "runs environment", t("arch.environment", "Environment"), &e, &places) {
                    self.architecture.runs.environment = Some(x);
                }
            });
            if self.may_look() && first_button(ui, t("arch.k_look", "Look…"), vec2(80.0, 26.0)).clicked() {
                self.ask_look(&e);
            }
            if self.there().is_some_and(|b| b.clusters.is_some()) && ui.button(t("arch.k_clusters", "Clusters that the server asks…")).clicked() {
                self.ask_clusters();
            }
        });
        let Some(a) = a else {
            ui.add_space(6.0);
            ui.label(RichText::new(t("arch.asking", "Asking the server…")).weak());
            return;
        };
        self.looked_lines(ui, &e, &a);
        if a.looks.is_empty() {
            ui.add_space(40.0);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new(t("arch.k_nothing", "Nobody looked at what runs here yet")).size(17.0));
                ui.set_max_width(520.0);
                wrapped(ui, t("arch.k_nothing_about", "What runs in Kubernetes can be held against this environment: what the model doesn't know, what's missing, and what's different. It's only looked at. Nothing is changed there, and nothing here by itself."), |t| t.weak());
            });
            return;
        }
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
            for s in Standing::ALL {
                let n = a.count(s);
                let on = self.architecture.runs.only == Some(s);
                let mut b = egui::Button::new(RichText::new(format!("{}  {n}", standing_word(s))).size(12.0)).corner_radius(9);
                if on {
                    b = b.fill(ui.visuals().widgets.active.bg_fill).stroke(Stroke::new(1.0, accent(ui.visuals().dark_mode)));
                }
                let b = ui.add_enabled(n > 0 || on, b);
                b.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, n > 0 || on, on, format!("{}: {n}", standing_word(s))));
                if b.clicked() {
                    self.architecture.runs.only = if on { None } else { Some(s) };
                }
            }
        });
        ui.add_space(4.0);
        let (x, y) = (a.clone(), a);
        let (i, j) = (e.clone(), e);
        self.split(ui, move |app, ui| app.runs_table(ui, &i, &x), move |app, ui| app.runs_pane(ui, &j, &y));
    }

    /// When it was looked at, and where.
    fn looked_lines(&mut self, ui: &mut Ui, environment: &str, a: &Against) {
        let all: Vec<(Id, String, i64, SeenBy)> = self.looks().iter().flat_map(|l| l.iter()).filter(|l| l.environment == environment).map(|l| (l.id.clone(), l.cluster.clone(), l.time, l.by)).collect();
        let may = self.may_look();
        let mut gone = None;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 2.0);
            for (id, cluster, time, by) in &all {
                ui.label(RichText::new(visual(&fill("arch.k_looked", "{cluster}: {when}, {by}", &[("cluster", cluster), ("when", &super::history::when(*time)), ("by", by_word(*by))]))).size(12.5).weak());
                if may && icon_button(ui, icons::CLOSE, &fill("arch.k_forget", "Forget what was found in {cluster}", &[("cluster", cluster)]), false, true, 18.0, "").clicked() {
                    gone = Some((id.clone(), cluster.clone()));
                }
            }
            if a.more {
                ui.label(RichText::new(t("arch.k_more", "There was more than is kept. Name the namespaces that matter")).size(12.5).color(bad(ui)));
            }
        });
        if let Some((id, cluster)) = gone {
            self.forget_look(&ui.ctx().clone(), &id, &cluster);
        }
    }

    fn forget_look(&mut self, ctx: &Context, id: &str, cluster: &str) {
        if self.shared().is_some() {
            return self.do_beside(ctx, "DELETE", &format!("/runs/{id}"), Value::Null, Then::Again(What::Runs));
        }
        self.settle();
        let done = self.session_mut().map(|s| s.forget_look(&format!("Forget what was found in {cluster}"), id));
        if let Some(Err(e)) = done {
            self.tell(e.message);
        }
    }

    fn runs_shown(&self, m: &Model, a: &Against) -> Vec<(String, String, usize)> {
        let p = &self.architecture.runs;
        let wanted = crate::architecture::plain_name(&p.search);
        a.rows.iter().enumerate().filter(|(_, r)| p.only.map_or(r.standing != Standing::LeftOut, |s| r.standing == s)).filter_map(|(i, r)| {
            let keys: Vec<String> = r.things.iter().map(|t| a.things[*t].key()).collect();
            let name = r.object.as_ref().map(|o| m.path_of(o)).or_else(|| keys.first().cloned())?;
            let fits = wanted.is_empty() || crate::architecture::plain_name(&name).contains(&wanted) || keys.iter().any(|k| k.contains(&wanted));
            // the same for as long as it's about the same
            fits.then(|| (r.object.as_ref().filter(|_| r.standing != Standing::LeftOut).map_or_else(|| format!("k:{name}"), |o| format!("o:{o}")), name, i))
        }).collect()
    }

    fn runs_table(&mut self, ui: &mut Ui, environment: &str, a: &Arc<Against>) {
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        let rows = self.runs_shown(&m, a);
        let mut table = std::mem::take(&mut self.architecture.runs.table);
        table.chosen.keep(|k| rows.iter().any(|r| r.0 == *k));
        count_line(ui, rows.len(), a.rows.len(), 0);
        if rows.is_empty() {
            if nothing_here(ui, a.rows.is_empty(), (t("arch.k_empty", "Nothing was found there"), t("arch.k_empty_about", "There's nothing running in these namespaces, and nothing in the model that should."))) {
                self.architecture.runs.only = None;
                self.architecture.runs.search.clear();
            }
            self.architecture.runs.table = table;
            return;
        }
        let ids: Vec<Id> = rows.iter().map(|r| r.0.clone()).collect();
        if self.dialog.is_none() {
            table.keys(ui, &ids);
        }
        if let Some(last) = table.chosen.ids.last().cloned().filter(|_| table.chosen.ids.len() > 1) {
            table.chosen.only(&last);
        }
        let cols = [
            Col { name: t("arch.what", "What"), width: -2.4, sort: None },
            Col { name: t("arch.k_standing", "Against the model"), width: 132.0, sort: None },
            Col { name: t("arch.k_ready", "Ready"), width: 76.0, sort: None },
            Col { name: t("arch.r_version", "Version"), width: 110.0, sort: None },
            Col { name: t("arch.k_in_cluster", "In the cluster"), width: -1.8, sort: None },
        ];
        let mut chosen = std::mem::take(&mut table.chosen);
        let dark = self.prefs.dark;
        table.show(ui, &cols, rows.len(), |ui, i, r, cells| {
            let (key, name, n) = &rows[i];
            let row = &a.rows[*n];
            let word = standing_word(row.standing);
            let resp = ground(ui, r, key, &format!("{name}: {word}, {}", if row.things.is_empty() { String::new() } else { format!("{} {}", count_word(row.ready), health_word(row.health)) }), chosen.has(key));
            let v = ui.visuals();
            let (ink, weak) = (v.text_color(), v.weak_text_color());
            let icon = match &row.object {
                Some(o) => m.objects.get(o).map_or(icons::DELETE, |o| super::shown_icon(&m, o)),
                None => row.things.first().map_or(icons::DELETE, |t| thing_icon(a.things[*t].kind)),
            };
            icons::paint(ui.painter(), square(cells[0].left() + 9.0, r, 15.0), icon, ink, 1.2);
            cell(ui.painter(), cells[0].with_min_x(cells[0].left() + 24.0), &visual(name), ink, 13.5);
            let c = shade(standing_color(row.standing), dark);
            pill(ui.painter(), cells[1], word, c.gamma_multiply(0.14), c);
            if !row.things.is_empty() && cells[2].is_positive() {
                ring(ui.painter(), pos2(cells[2].left() + 8.0, r.center().y), 6.0, row.health, row.ready, dark);
                cell(ui.painter(), cells[2].with_min_x(cells[2].left() + 20.0), &count_word(row.ready), ink, 12.5);
            }
            cell(ui.painter(), cells[3], &visual(row.version.as_deref().unwrap_or_default()), ink, 12.5);
            let keys: Vec<String> = row.things.iter().map(|t| a.things[*t].key()).collect();
            cell(ui.painter(), cells[4], &visual(&keys.join(", ")), weak, 12.0);
            if resp.clicked() {
                chosen.only(key);
            }
        });
        let _ = environment;
        table.chosen = chosen;
        self.architecture.runs.table = table;
    }

    fn runs_pane(&mut self, ui: &mut Ui, environment: &str, a: &Arc<Against>) {
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        let one = self.architecture.runs.table.chosen.one().cloned();
        let row = one.and_then(|k| self.runs_shown(&m, a).into_iter().find(|r| r.0 == k)).map(|r| (r.1, a.rows[r.2].clone()));
        let Some((name, r)) = row else {
            ui.add_space(30.0);
            ui.label(RichText::new(t("arch.k_about", "Choose one to see what's different, to say what it is, to leave it out with a reason, or to take it over into the model. Nothing here changes what runs.")).weak());
            return;
        };
        let dark = self.prefs.dark;
        wrapped(ui, &visual(&name), |t| t.size(15.0));
        ui.horizontal(|ui| {
            let c = shade(standing_color(r.standing), dark);
            let (at, _) = ui.allocate_exact_size(vec2(130.0, 20.0), Sense::hover());
            pill(ui.painter(), at, standing_word(r.standing), c.gamma_multiply(0.14), c);
        });
        if !r.things.is_empty() {
            ui.horizontal(|ui| {
                let (at, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
                ring(ui.painter(), at.center(), 6.5, r.health, r.ready, dark);
                let text = [count_word(r.ready), health_word(r.health).to_string()].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ");
                ui.label(RichText::new(text).size(13.0));
            });
        }
        if !r.differences.is_empty() {
            head(ui, t("arch.k_differs", "What's different"));
            for d in &r.differences {
                wrapped(ui, &format!("·  {}", visual(&difference_word(d))), |t| t);
            }
        }
        if let Some(why) = &r.left {
            head(ui, t("arch.k_left_out", "Left out"));
            wrapped(ui, why, |t| t);
        }
        if r.standing == Standing::OnlyModel {
            head(ui, t("arch.k_what_now", "What that can mean"));
            wrapped(ui, t("arch.k_only_model_about", "The model says that it runs here, and nothing that was found is it. It can be called something else there: choose that in the list, and say what it is. Or it isn't there any more."), |t| t);
        }
        if let Some(o) = r.object.as_ref().and_then(|o| m.objects.get(o)) {
            if Self::way(ui, super::shown_icon(&m, o), t("arch.k_show_object", "Show it in the list of objects"), true) {
                return self.show_row(Kind::Object, &o.id.clone());
            }
            if !r.said && !r.things.is_empty() {
                ui.label(RichText::new(t("arch.k_by_name", "It's taken for this one by its name. Nobody said so yet.")).size(12.0).weak());
            }
        }
        if !r.things.is_empty() {
            head(ui, t("arch.k_in_cluster", "In the cluster"));
            for i in r.things.iter().take(LISTED) {
                self.thing_lines(ui, a, &a.things[*i]);
            }
            if r.things.len() > LISTED {
                ui.label(RichText::new(fill("arch.n_more", "{n} more", &[("n", &(r.things.len() - LISTED).to_string())])).size(12.0).weak());
            }
        }
        if !self.view && *self.session().map_or(&Showing::Base(Id::new()), |s| s.showing()) != Showing::Base(Id::new()) {
            self.runs_deeds(ui, environment, a, &r, &m);
        }
        ui.add_space(14.0);
    }

    fn thing_lines(&self, ui: &mut Ui, a: &Against, x: &Thing) {
        ui.horizontal(|ui| {
            let (at, _) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
            icons::paint(ui.painter(), at, thing_icon(x.kind), ui.visuals().text_color(), 1.2);
            ui.add(egui::Label::new(RichText::new(visual(&format!("{} {}", x.kind.word(), x.name))).size(13.0)).truncate());
        });
        let weak = |ui: &mut Ui, s: String| wrapped(ui, &visual(&s), |t| t.size(12.0).weak());
        weak(ui, fill("arch.k_namespace", "in {namespace}", &[("namespace", &x.namespace)]));
        for i in &x.images {
            weak(ui, i.clone());
        }
        // the ways that lead there
        let key = x.key();
        let ways: Vec<&Thing> = a.things.iter().filter(|t| t.leads.contains(&key)).collect();
        for w in ways.iter().take(4) {
            let doors: Vec<&Thing> = a.things.iter().filter(|t| t.leads.contains(&w.key())).collect();
            let at: Vec<String> = doors.iter().flat_map(|d| d.at.iter().cloned()).take(4).collect();
            let at = if at.is_empty() { w.at.iter().map(|p| format!(":{p}")).collect::<Vec<_>>().join(", ") } else { at.join(", ") };
            weak(ui, fill("arch.k_reached", "reached by {name} {at}", &[("name", &w.name), ("at", &at)]));
        }
        if !x.kind.is_work() && !x.at.is_empty() {
            weak(ui, x.at.join(", "));
        }
    }

    /// What can be done about one: each is a change of the model, and a step that can be taken back.
    fn runs_deeds(&mut self, ui: &mut Ui, environment: &str, a: &Arc<Against>, r: &Row, m: &Model) {
        let keys: Vec<String> = r.things.iter().map(|i| a.things[*i].key()).collect();
        let Some(first) = r.things.first().map(|i| a.things[*i].clone()) else {
            return;
        };
        let say = |t: Option<Tie>| keys.iter().map(|k| runs::say(environment, k, t.clone())).collect::<Vec<_>>();
        let what = first.name.clone();
        if r.standing == Standing::LeftOut {
            ui.add_space(6.0);
            if ui.button(t("arch.look_again", "Look at it again")).clicked() {
                self.carry_out(&format!("Look at {what} again"), say(None));
            }
            return;
        }
        // what it is
        let title = t("arch.k_is", "It's");
        head(ui, title);
        let all: Vec<(Id, String)> = m.objects.values().filter(|o| o.kind.runs() || o.kind == ObjectKind::Infrastructure && o.domain == environment).map(|o| (o.id.clone(), m.path_of(&o.id))).collect();
        let none = t("arch.k_nobody_said", "Nobody said yet");
        match pick_from(ui, "runs is", title, r.object.as_ref(), none, all, (false, r.said)) {
            Some(Picked::One(o)) => {
                let name = m.name_of(Kind::Object, &o);
                self.carry_out(&format!("{what} is {name}"), say(Some(Tie { of: Some(o.clone()), ..Default::default() })));
                self.architecture.runs.table.chosen.only(&format!("o:{o}"));
                return;
            }
            Some(Picked::Nothing) => {
                self.carry_out(&format!("Nobody knows what {what} is"), say(None));
                return;
            }
            _ => {}
        }
        if r.object.is_some() && !r.said && ui.button(t("arch.k_right", "That's right")).on_hover_text(t("arch.k_right_about", "Then it stays that one, whatever it's called")).clicked() {
            self.carry_out(&format!("{what} is {}", r.object.as_ref().map(|o| m.name_of(Kind::Object, o)).unwrap_or_default()), say(Some(Tie { of: r.object.clone(), ..Default::default() })));
            return;
        }
        if let Some(c) = runs::with_count(m, r)
            && ui.button(t("arch.k_take_count", "Have the model say how many")).clicked()
        {
            self.carry_out(&format!("As many {what} as there are"), vec![c]);
            return;
        }
        if let Some(Difference::Version { runs: is, .. }) = r.differences.iter().find(|d| matches!(d, Difference::Version { .. }))
            && self.may_look()
            && ui.button(fill("arch.k_note_release", "Note {version} as a release…", &[("version", is)])).clicked()
        {
            self.ask_release(r.object.iter().cloned().collect(), Some(environment.into()));
            if let Some(Dialog::Architecture(ArchitectureDialog::Release(d))) = &mut self.dialog {
                d.release.version = is.clone();
            }
            return;
        }
        let no_instance = r.differences.contains(&Difference::NoInstance);
        if (r.object.is_none() || no_instance) && first.kind.is_work() {
            self.take_over_part(ui, environment, a, r, &first, m);
        }
        if r.object.is_none() || r.said || !r.things.is_empty() {
            head(ui, t("arch.leave_out", "Leave it out of the model"));
            let label = t("arch.leave_out_why", "Why it isn't in there");
            let reason = &mut self.architecture.runs.reason;
            let e = ui.add(egui::TextEdit::multiline(reason).desired_rows(2).desired_width(f32::INFINITY).hint_text(label).char_limit(500));
            e.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, label));
            let said = reason.trim().to_string();
            if ui.add_enabled(!said.is_empty(), egui::Button::new(t("arch.leave_out_button", "Leave out"))).on_disabled_hover_text(t("arch.leave_say_why", "Say why first")).clicked() {
                reason.clear();
                self.carry_out(&format!("Leave {what} out"), say(Some(Tie { left: Some(said), ..Default::default() })));
            }
        }
    }

    /// Has the model have it: an instance of what it is, or something new with one.
    fn take_over_part(&mut self, ui: &mut Ui, environment: &str, a: &Arc<Against>, r: &Row, x: &Thing, m: &Model) {
        let key = x.key();
        if self.architecture.runs.new.0 != key {
            let system = a.rows.iter().filter(|r| r.things.iter().any(|i| a.things[*i].namespace == x.namespace)).filter_map(|r| r.object.as_ref()).filter_map(|o| m.objects.get(o)).find_map(|o| if o.kind == ObjectKind::System { Some(o.id.clone()) } else { o.parent.clone() });
            let system = system.or_else(|| super::c4::only(&m.objects.values().filter(|o| o.kind == ObjectKind::System && !o.external).map(|o| o.id.clone()).collect::<Vec<_>>()));
            self.architecture.runs.new = (key, name_from(&x.name), system, runs::likely_node(m, a, x, environment), x.kind == ThingKind::StatefulSet);
        }
        let mut n = std::mem::take(&mut self.architecture.runs.new);
        head(ui, t("arch.k_take_over", "Take it over into the model"));
        if r.object.is_none() {
            field(ui, t("arch.name", "Name"), &mut n.1, None);
            let systems: Vec<(Id, String)> = m.objects.values().filter(|o| o.kind == ObjectKind::System).map(|o| (o.id.clone(), m.path_of(&o.id))).collect();
            let label = t("arch.k_in_system", "In the system");
            head(ui, label);
            if let Some(Picked::One(s)) = search_pick(ui, "runs system", label, n.2.as_ref(), t("arch.k_choose_system", "Choose one"), systems, false) {
                n.2 = Some(s);
            }
            ui.checkbox(&mut n.4, t("arch.k_as_store", "It keeps data, so it's a store"));
        }
        let nodes: Vec<(Id, String)> = m.objects.values().filter(|o| o.kind == ObjectKind::Node && o.domain == environment).map(|o| (o.id.clone(), m.path_of(&o.id))).collect();
        if nodes.len() > 1 {
            let label = t("arch.k_on_node", "On the node");
            head(ui, label);
            if let Some(Picked::One(s)) = search_pick(ui, "runs node", label, n.3.as_ref(), t("arch.k_choose_node", "Choose one"), nodes, false) {
                n.3 = Some(s);
            }
        }
        let of = match &r.object {
            Some(o) => Some(As::Object(o.clone())),
            None => n.2.clone().filter(|_| !n.1.trim().is_empty()).map(|system| As::New { name: n.1.clone(), system, store: n.4 }),
        };
        let node = n.3.clone();
        self.architecture.runs.new = n;
        let closed = self.only_proposals() && self.session().is_some_and(|s| *s.showing() == Showing::Current);
        let (mut add, mut propose) = (false, false);
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            let why = t("arch.k_say_what", "Give it a name and say which system it's in");
            if !closed {
                add = ui.add_enabled(of.is_some(), egui::Button::new(t("arch.k_add", "Add it"))).on_disabled_hover_text(why).clicked();
            }
            if self.session().is_some_and(|s| *s.showing() == Showing::Current) {
                propose = ui.add_enabled(of.is_some(), egui::Button::new(t("arch.k_propose", "Propose it"))).on_disabled_hover_text(why).clicked();
            }
        });
        if !add && !propose {
            return;
        }
        let Some((commands, o)) = of.and_then(|of| taken_over(m, environment, x, &of, node.as_deref(), &mut new_id)) else { return };
        if let Err(e) = crate::architecture::would(m, &commands, now_ms()) {
            return self.tell(e.message);
        }
        let label = format!("Take over {}", x.name);
        if add {
            if self.carry_out(&label, commands) {
                self.architecture.runs.table.chosen.only(&format!("o:{o}"));
            }
            return;
        }
        let name = format!("{} from the cluster", x.name);
        let about = format!("Found running in {}, and not in the model.\n\n{}\n{}", m.name_of(Kind::Environment, environment), x.key(), x.images.join("\n"));
        let Some(id) = self.session_mut().map(|s| s.new_draft(&name, &about)) else { return };
        self.open_draft(&id);
        let made: Vec<Id> = commands.iter().filter_map(|c| if let Command::Put { record } = c { Some(record.id().into()) } else { None }).collect();
        if self.carry_out(&label, commands) {
            // what's new in a proposal is planned, but this is there already
            let live = made.into_iter().map(|id| Command::Patch { kind: Kind::Object, id, fields: super::fields(json!({ "status": Status::Live })) }).collect();
            self.carry_out("It's there already", live);
            self.tell(fill("arch.was_proposed", "“{name}” has it. Merge it once it's right", &[("name", &name)]));
            self.architecture.drafts.chosen = Some(id);
            self.turn_to(Page::Drafts);
        }
    }

    // ------------------------------------------------------------------------ looking

    pub fn ask_look(&mut self, environment: &str) {
        self.settle();
        // only whether it's there, which asks nobody
        let at = if cfg!(target_arch = "wasm32") { None } else { self.architecture.kubectl.clone().or_else(find) };
        let from = if at.is_some() { From::Kubectl } else { From::Text };
        self.dialog = Some(Dialog::Architecture(ArchitectureDialog::Look(Box::new(LookDialog {
            environment: environment.into(), from, at, contexts: None, context: String::new(), namespaces: String::new(), cluster: String::new(), text: String::new(), knowing: None, looking: None, sent: false, fresh: true, problem: None,
        }))));
    }

    /// Takes what's in files that somebody chose: what `kubectl` wrote, or manifests.
    pub(crate) fn look_from_files(&mut self, paths: &[PathBuf]) {
        let mut all = String::new();
        let mut trouble = None;
        for p in paths.iter().take(200) {
            let large = std::fs::metadata(p).is_ok_and(|m| m.len() > runs::MOST_BYTES as u64);
            match if large { Err(fill("arch.k_large", "{file} is larger than {n} MB", &[("file", &crate::app::file_name(p)), ("n", &(runs::MOST_BYTES >> 20).to_string())])) } else { crate::app::read_file(p).map_err(|e| e.to_string()) } {
                Ok(b) if all.len() + b.len() <= runs::MOST_BYTES => {
                    if !all.is_empty() {
                        all.push_str("\n---\n");
                    }
                    all.push_str(&String::from_utf8_lossy(&b));
                }
                Ok(_) => trouble = Some(t("arch.k_large_all", "That's too much at once").to_string()),
                Err(e) => trouble = Some(e),
            }
        }
        if let Some(Dialog::Architecture(ArchitectureDialog::Look(d))) = &mut self.dialog {
            d.from = From::Text;
            d.problem = trouble;
            if d.problem.is_none() {
                // it's shown, so that whoever chose it sees what's taken. All of it would be too much for that
                d.chosen(all);
                if d.cluster.is_empty() && let [p] = paths {
                    d.cluster = Path::new(p).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
                }
            }
        }
    }

    /// Returns whether it stays open.
    pub(super) fn look_dialog(&mut self, ui: &mut Ui, d: &mut LookDialog) -> bool {
        ui.set_width(480.0);
        let ctx = ui.ctx().clone();
        let Some(m) = self.session().map(|s| s.current().clone()) else { return false };
        let place = m.name_of(Kind::Environment, &d.environment);
        if d.sent && let Some(x) = self.came_back() {
            d.sent = false;
            match x {
                Ok(_) => {
                    if let Some(b) = self.beside_mut() {
                        b.want_again(What::Runs);
                    }
                    return false;
                }
                Err(e) => d.problem = Some(e),
            }
        }
        if let Some(r) = &d.knowing {
            match r.try_recv() {
                Ok(Ok((all, now))) => {
                    (d.context, d.contexts, d.knowing) = (now.or_else(|| super::c4::only(&all)).unwrap_or_default(), Some(all), None);
                }
                Ok(Err(e)) => (d.problem, d.contexts, d.knowing) = (Some(e), Some(vec![]), None),
                Err(TryRecvError::Empty) => {}
                Err(_) => d.knowing = None,
            }
        }
        if let Some(r) = &d.looking {
            match r.try_recv() {
                Ok(Ok(f)) => {
                    d.looking = None;
                    if !self.take_look(&ctx, d, f, SeenBy::Kubectl) {
                        return false;
                    }
                }
                Ok(Err(e)) => (d.problem, d.looking) = (Some(e), None),
                Err(TryRecvError::Empty) => {}
                Err(_) => d.looking = None,
            }
        }
        ui.heading(visual(&fill("arch.k_look_title", "What runs in {place}", &[("place", &place)])));
        about(ui, t("arch.k_look_about", "Only names, images and how many there are is taken. Variables, annotations and secrets are passed over while it's read. Nothing is changed in the cluster."));
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            if d.at.is_some() {
                ui.selectable_value(&mut d.from, From::Kubectl, t("arch.k_from_kubectl", "With kubectl on this computer"));
            }
            ui.selectable_value(&mut d.from, From::Text, t("arch.k_from_text", "From what kubectl wrote, or manifests"));
        });
        ui.add_space(2.0);
        let busy = d.looking.is_some() || d.knowing.is_some() || d.sent;
        match (d.from, d.at.clone()) {
            (From::Kubectl, Some(at)) => {
                match &d.contexts {
                    None => {
                        about(ui, t("arch.k_ask_contexts_about", "It's asked which clusters it knows, and nothing else yet."));
                        if ui.add_enabled(!busy, egui::Button::new(t("arch.k_ask_contexts", "Which clusters does it know?"))).clicked() {
                            d.problem = None;
                            d.knowing = Some(crate::ai::aside(&ctx, move || contexts(&at)));
                        }
                    }
                    Some(all) => {
                        let label = t("arch.k_context", "Cluster (context)");
                        head(ui, label);
                        let all: Vec<(String, String)> = all.iter().map(|c| (c.clone(), c.clone())).collect();
                        if all.is_empty() {
                            ui.label(RichText::new(t("arch.k_no_contexts", "It knows none")).weak());
                        } else if let Some(c) = pick(ui, "kube context", label, &d.context, &all) {
                            d.context = c;
                        }
                    }
                }
            }
            _ => {
                ui.horizontal(|ui| {
                    if ui.button(t("arch.k_choose_files", "Choose files…")).clicked() {
                        self.ask = Some(Ask::Runs);
                    }
                    ui.label(RichText::new(t("arch.k_or_paste", "or paste it here")).size(12.5).weak());
                });
                let label = t("arch.k_text", "What kubectl wrote");
                let hint = "kubectl get deploy,sts,ds,cj,svc,ing -A -o json";
                egui::ScrollArea::vertical().max_height(130.0).id_salt("k text").show(ui, |ui| {
                    match d.hidden_size() {
                        Some(n) => drop(ui.label(RichText::new(fill("arch.k_chosen", "{n} kB were chosen", &[("n", &(n >> 10).max(1).to_string())])).size(13.0))),
                        None => {
                            let e = ui.add(egui::TextEdit::multiline(&mut d.text).desired_rows(6).desired_width(f32::INFINITY).font(egui::TextStyle::Monospace).hint_text(hint));
                            e.widget_info(|| egui::WidgetInfo::labeled(egui::Role::MultilineTextInput, true, label));
                        }
                    }
                });
            }
        }
        let mut fresh = d.fresh;
        ui.columns(2, |c| {
            field(&mut c[0], t("arch.k_namespaces", "Only these namespaces"), &mut d.namespaces, None).on_hover_text(t("arch.k_namespaces_about", "With commas between. Without any it's all but those of the cluster itself (kube-…)"));
            field(&mut c[1], t("arch.k_cluster", "What it's called here"), &mut d.cluster, Some(&mut fresh)).on_hover_text(t("arch.k_cluster_about", "What's found there later takes the place of this"));
        });
        d.fresh = fresh;
        super::delivery_hooks::trouble(ui, d.problem.as_deref());
        ui.add_space(8.0);
        let ready = match d.from {
            From::Kubectl => !d.context.is_empty(),
            From::Text => !d.text.trim().is_empty(),
        };
        let mut keep = true;
        ui.horizontal(|ui| {
            if ui.add_enabled_ui(ready && !busy, |ui| first_button(ui, t("arch.k_do_look", "Look"), vec2(90.0, 28.0)).clicked()).inner {
                d.problem = None;
                let spaces = split_names(&d.namespaces);
                match (d.from, d.at.clone()) {
                    (From::Kubectl, Some(at)) => {
                        if d.cluster.trim().is_empty() {
                            d.cluster = d.context.clone();
                        }
                        let context = d.context.clone();
                        d.looking = Some(crate::ai::aside(&ctx, move || look(&at, &context, &spaces)));
                    }
                    _ => match runs::read(&d.text, &spaces) {
                        Ok(f) if f.things.is_empty() => d.problem = Some(t("arch.k_none_in_it", "There's nothing in it that runs").into()),
                        Ok(f) => {
                            let by = if f.is_live { SeenBy::File } else { SeenBy::Manifests };
                            keep = self.take_look(&ctx, d, f, by);
                        }
                        Err(e) => d.problem = Some(e),
                    },
                }
            }
            if busy {
                ui.spinner();
            }
            if ui.button(t("buttons.cancel", "Cancel")).clicked() {
                keep = false;
            }
        });
        keep
    }

    /// Keeps what was found. Gives whether the dialog has to wait for the server.
    fn take_look(&mut self, ctx: &Context, d: &mut LookDialog, f: Found, by: SeenBy) -> bool {
        let cluster = if d.cluster.trim().is_empty() { "Kubernetes".to_string() } else { d.cluster.trim().to_string() };
        self.architecture.runs.environment = Some(d.environment.clone());
        self.architecture.runs.on = true;
        if self.shared().is_some() {
            d.sent = true;
            self.do_beside(ctx, "PUT", "/runs", json!({ "environment": d.environment, "cluster": cluster, "time": now_ms(), "things": f.things, "more": f.more, "by": by }), Then::Dialog);
            return true;
        }
        let l = Look { id: new_id(), environment: d.environment.clone(), cluster: cluster.clone(), by, time: now_ms(), things: f.things, more: f.more, extra: Map::new() };
        match self.session_mut().map(|s| s.keep_look(&format!("Look at what runs in {cluster}"), l)) {
            Some(Err(e)) => {
                d.problem = Some(e.message);
                true
            }
            _ => false,
        }
    }

    // --------------------------------------------------------------- clusters of the server

    fn ask_clusters(&mut self) {
        self.settle();
        if let Some(b) = self.beside_mut() {
            b.want_again(What::Runs);
        }
        self.dialog = Some(Dialog::Architecture(ArchitectureDialog::Clusters(Box::default())));
    }

    /// Returns whether it stays open.
    pub(super) fn cluster_dialog(&mut self, ui: &mut Ui, d: &mut ClusterDialog) -> bool {
        ui.set_width(500.0);
        let ctx = ui.ctx().clone();
        if d.sent && let Some(a) = self.came_back() {
            d.sent = false;
            match a {
                Ok(_) => {
                    d.at = At::List;
                    if let Some(b) = self.beside_mut() {
                        b.want_again(What::Runs);
                    }
                }
                Err(e) => d.problem = Some(e),
            }
        }
        let Some(m) = self.session().map(|s| s.current().clone()) else { return false };
        let (mut keep, mut next) = (true, None);
        match &mut d.at {
            At::List => {
                ui.heading(t("arch.k_clusters_title", "Clusters that the server asks"));
                about(ui, t("arch.k_clusters_about", "With a token that may only read. It's kept encrypted and never shown again. A cluster can also tell of itself, and then it needn't be reachable from here."));
                ui.add_space(4.0);
                let l = self.there().and_then(|b| b.clusters.clone()).unwrap_or_default();
                egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                    for c in &l {
                        ui.push_id(c["id"].as_str().unwrap_or_default(), |ui| self.cluster_row(ui, &m, c, &mut next));
                        ui.separator();
                    }
                });
                if l.is_empty() {
                    ui.label(RichText::new(t("arch.h_none", "There's none yet.")).weak());
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if first_button(ui, t("arch.k_new_cluster", "New cluster…"), vec2(120.0, 28.0)).clicked() {
                        let environment = self.runs_environment(&m).unwrap_or_default();
                        next = Some(At::Edit(Box::new(Form { environment, minutes: 15, fresh: true, ..Default::default() })));
                    }
                    keep = !ui.button(t("buttons.close", "Close")).clicked();
                });
            }
            At::Edit(f) => {
                ui.heading(if f.id.is_some() { t("arch.k_edit_cluster", "Change this cluster") } else { t("arch.k_new_cluster_title", "New cluster") });
                let mut fresh = f.fresh;
                ui.columns(2, |c| {
                    field(&mut c[0], t("arch.name", "Name"), &mut f.name, Some(&mut fresh));
                    let ui = &mut c[1];
                    ui.label(RichText::new(t("arch.k_for_environment", "What's found is held against")).size(12.0));
                    let all: Vec<(Id, String)> = m.environments_in_order().iter().map(|e| (e.id.clone(), e.name.clone())).collect();
                    ui.add_enabled_ui(f.id.is_none(), |ui| {
                        if let Some(e) = pick(ui, "cluster environment", t("arch.k_for_environment", "What's found is held against"), &f.environment, &all) {
                            f.environment = e;
                        }
                    });
                });
                f.fresh = fresh;
                field(ui, t("arch.k_address", "Address, such as https://192.168.1.10:6443"), &mut f.address, None);
                let label = if f.id.is_some() { t("arch.k_token_again", "Token (only if it's another one)") } else { t("arch.k_token", "Token") };
                ui.label(RichText::new(label).size(12.0));
                ui.add(egui::TextEdit::singleline(&mut f.token).password(true).desired_width(f32::INFINITY).margin(egui::Margin::symmetric(8, 5))).widget_info(|| egui::WidgetInfo::labeled(egui::Role::PasswordInput, true, label));
                let label = if f.own_ca { t("arch.k_ca_again", "Certificates of the cluster (only if they're others)") } else { t("arch.k_ca", "Certificates of the cluster, if it made its own") };
                ui.label(RichText::new(label).size(12.0));
                egui::ScrollArea::vertical().max_height(70.0).id_salt("ca").show(ui, |ui| {
                    ui.add(egui::TextEdit::multiline(&mut f.ca).desired_rows(3).desired_width(f32::INFINITY).font(egui::TextStyle::Monospace).hint_text("-----BEGIN CERTIFICATE-----")).widget_info(|| egui::WidgetInfo::labeled(egui::Role::MultilineTextInput, true, label));
                });
                ui.columns(2, |c| {
                    field(&mut c[0], t("arch.k_namespaces", "Only these namespaces"), &mut f.namespaces, None);
                    let ui = &mut c[1];
                    let label = t("arch.k_how_often", "How often it's asked");
                    ui.label(RichText::new(label).size(12.0));
                    let all: Vec<(i64, String)> = [5, 15, 60, 360, 1440].into_iter().map(|n| (n, super::delivery::lasts(n * 60_000))).collect();
                    if let Some(n) = pick(ui, "cluster minutes", label, &f.minutes, &all) {
                        f.minutes = n;
                    }
                });
                super::delivery_hooks::trouble(ui, d.problem.as_deref());
                ui.add_space(8.0);
                let fits = !f.name.trim().is_empty() && !f.address.trim().is_empty() && (f.id.is_some() || !f.token.trim().is_empty()) && !d.sent;
                ui.horizontal(|ui| {
                    if ui.add_enabled_ui(fits, |ui| first_button(ui, t("buttons.save", "Save"), vec2(90.0, 28.0)).clicked()).inner {
                        (d.sent, d.problem) = (true, None);
                        let mut v = json!({ "name": f.name.trim(), "address": f.address.trim(), "namespaces": split_names(&f.namespaces), "minutes": f.minutes });
                        if !f.token.trim().is_empty() {
                            v["token"] = json!(f.token.trim());
                        }
                        if !f.ca.trim().is_empty() {
                            v["ca"] = json!(f.ca.trim());
                        }
                        match &f.id {
                            Some(id) => self.do_beside(&ctx, "PATCH", &format!("/clusters/{id}"), v, Then::Dialog),
                            None => {
                                v["environment"] = json!(f.environment);
                                self.do_beside(&ctx, "POST", "/clusters", v, Then::Dialog);
                            }
                        }
                    }
                    if ui.button(t("buttons.cancel", "Cancel")).clicked() {
                        next = Some(At::List);
                    }
                });
            }
            At::Delete(id, name) => {
                ui.heading(visual(&fill("arch.h_delete_title", "Delete “{name}”?", &[("name", name)])));
                wrapped(ui, t("arch.k_delete_about", "Its address and its token are gone then. What was found there last stays until you forget that too."), |t| t);
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.add_enabled(!d.sent, egui::Button::new(RichText::new(t("buttons.delete", "Delete")).color(bad(ui)))).clicked() {
                        self.do_beside(&ctx, "DELETE", &format!("/clusters/{id}"), Value::Null, Then::Again(What::Runs));
                        next = Some(At::List);
                    }
                    if ui.button(t("buttons.cancel", "Cancel")).clicked() {
                        next = Some(At::List);
                    }
                });
            }
        }
        if let Some(n) = next {
            (d.at, d.problem) = (n, None);
        }
        keep
    }

    fn cluster_row(&mut self, ui: &mut Ui, m: &Model, c: &Value, next: &mut Option<At>) {
        let text = |k: &str| c[k].as_str().unwrap_or_default().to_string();
        let (id, name) = (text("id"), text("name"));
        ui.horizontal(|ui| {
            let mut on = c["active"] == true;
            let label = fill("arch.h_active", "{name} is on", &[("name", &name)]);
            let r = ui.checkbox(&mut on, "");
            r.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, on, &label));
            if r.changed() {
                self.do_beside(&ui.ctx().clone(), "PATCH", &format!("/clusters/{id}"), json!({ "active": on }), Then::Again(What::Runs));
            }
            ui.label(RichText::new(visual(&name)).strong());
            ui.label(RichText::new(visual(&format!("{}  ·  {}", m.name_of(Kind::Environment, c["environment"].as_str().unwrap_or_default()), text("address")))).size(12.5).weak());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if icon_button(ui, icons::DELETE, &fill("arch.h_delete", "Delete {name}", &[("name", &name)]), false, true, 24.0, "").clicked() {
                    *next = Some(At::Delete(id.clone(), name.clone()));
                }
                if icon_button(ui, icons::PENCIL, &fill("arch.h_edit", "Change {name}", &[("name", &name)]), false, true, 24.0, "").clicked() {
                    let spaces: Vec<String> = serde_json::from_value(c["namespaces"].clone()).unwrap_or_default();
                    *next = Some(At::Edit(Box::new(Form {
                        id: Some(id.clone()), environment: text("environment"), name: name.clone(), address: text("address"), own_ca: c["ownCa"] == true, namespaces: spaces.join(", "), minutes: c["minutes"].as_i64().unwrap_or(15), fresh: true,
                        ..Default::default()
                    })));
                }
                if ui.button(RichText::new(t("arch.k_ask_now", "Ask now")).size(12.5)).clicked() {
                    self.do_beside(&ui.ctx().clone(), "POST", &format!("/clusters/{id}/ask"), json!({}), Then::Again(What::Runs));
                }
            });
        });
        match (c["trouble"].as_str(), c["worked"].as_i64()) {
            (Some(p), _) => {
                let red = bad(ui);
                wrapped(ui, &visual(p), |t| t.size(12.0).color(red));
            }
            (_, Some(at)) => drop(ui.label(RichText::new(fill("arch.k_worked", "It answered {when}", &[("when", &super::history::when(at))])).size(12.0).weak())),
            _ => drop(ui.label(RichText::new(t("arch.k_not_asked", "It wasn't asked yet")).size(12.0).weak())),
        }
    }

    // ------------------------------------------------------------------------ on diagrams

    /// Turns the rings on a deployment diagram on and off.
    pub(super) fn rings_button(&mut self, ui: &mut Ui) {
        let Some(e) = self.diagram().filter(|d| d.level == Level::Deployment).and_then(|d| d.environment.clone()) else { return };
        if self.shared().is_some() && self.there().is_none() || !self.looks().is_some_and(|l| l.iter().any(|l| l.environment == e)) {
            return;
        }
        let on = self.architecture.runs.on_diagrams;
        if icon_button(ui, RUNNING, t("arch.k_on_diagram", "Show what runs, and how it is"), on, true, 28.0, "").clicked() {
            self.architecture.runs.on_diagrams = !on;
        }
    }

    /// Says at each instance and node how many of it are ready. It's a way to look at it: nothing of it is on the diagram itself.
    pub(super) fn show_rings(&mut self, ctx: &Context, at: Pos2) {
        if !self.architecture.runs.on_diagrams {
            return;
        }
        let Some(d) = self.diagram().filter(|d| d.level == Level::Deployment) else { return };
        let (Some(e), Some(m)) = (d.environment.clone(), self.session().map(|s| s.model().clone())) else { return };
        let Some(a) = self.runs_against(&e).filter(|a| !a.looks.is_empty()) else { return };
        let all: Rings = match &self.architecture.runs.ringed {
            Some((of, r)) if Arc::ptr_eq(of, &a) => r.clone(),
            _ => {
                let Some(s) = self.session() else { return };
                let r = Arc::new(rings(&m, s.graph(), &a, &e));
                self.architecture.runs.ringed = Some((a.clone(), r.clone()));
                r
            }
        };
        let zoom = self.canvas.view().1 as f32;
        if zoom < 0.35 {
            return;
        }
        let (seen, dark) = (self.canvas.rect, self.prefs.dark);
        let size = (12.0 * zoom).clamp(8.5, 16.0);
        let when = a.time.map(super::history::when).unwrap_or_default();
        let area = egui::Area::new(egui::Id::unique("what runs")).order(egui::Order::Background).interactable(false).fixed_pos(seen.min).constrain(false);
        area.show(ctx, |ui| {
            ui.set_clip_rect(seen);
            let v = ui.visuals().clone();
            for p in d.placements.values() {
                let (Some(o), Some((h, ready))) = (m.objects.get(&p.object), all.get(&p.object)) else { continue };
                // at the other corner than the version, and beside it: above are the names of what it's in, and inside is how many there are
                let corner = self.canvas.to_screen([p.x + p.width, p.y]);
                if !seen.expand(80.0).contains(corner) {
                    continue;
                }
                let text = count_word(*ready);
                let g = ui.painter().layout_no_wrap(text.clone(), FontId::proportional(size), v.text_color());
                let wide = if text.is_empty() { size * 1.5 } else { g.size().x + size * 2.0 };
                let r = Rect::from_min_size(pos2(corner.x - size * 0.6, corner.y - (g.size().y + 6.0) * 0.4), vec2(wide, g.size().y + 6.0));
                let resp = ui.interact(r, ui.scope_id().with(("ring", &p.id)), Sense::hover());
                let label = fill("arch.k_ring", "{name}: {ready} {health}, {when}", &[("name", &o.name), ("ready", &text), ("health", health_word(*h)), ("when", &when)]);
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &label));
                ui.painter().rect(r, r.height() / 2.0, v.panel_fill, Stroke::new(1.0, shade(health_color(*h), dark).gamma_multiply(0.7)), egui::StrokeKind::Inside);
                ring(ui.painter(), pos2(r.left() + size * 0.85, r.center().y), size * 0.42, *h, *ready, dark);
                ui.painter().galley(pos2(r.left() + size * 1.55, r.top() + 3.0), g, v.text_color());
            }
        });
        // when that was, as it's only as true as it's new
        let line = egui::Area::new(egui::Id::unique("when it ran")).order(egui::Order::Background).interactable(false).fixed_pos(at).constrain(false);
        line.show(ctx, |ui| {
            egui::Frame::new().fill(ui.visuals().panel_fill.gamma_multiply(0.92)).corner_radius(5).inner_margin(egui::Margin::symmetric(8, 3)).show(ui, |ui| {
                let clusters: Vec<&str> = a.looks.iter().map(|l| l.0.as_str()).collect();
                ui.label(RichText::new(visual(&fill("arch.k_as_of", "What runs, as of {when} ({clusters})", &[("when", &when), ("clusters", &clusters.join(", "))]))).size(12.0).color(if old(a.time) { bad(ui) } else { ui.visuals().weak_text_color() }));
            });
        });
    }
}

/// Whether it's so long ago that it says little about now.
fn old(time: Option<i64>) -> bool {
    time.is_some_and(|t| now_ms() - t > 7 * 24 * 60 * 60 * 1000)
}

impl LookDialog {
    /// A long text is only kept, as nobody reads it and laying it out takes long.
    fn chosen(&mut self, text: String) {
        self.text = text;
    }

    fn hidden_size(&self) -> Option<usize> {
        (self.text.len() > 20_000).then_some(self.text.len())
    }

    /// Whether something is being asked.
    pub fn is_busy(&self) -> bool {
        self.knowing.is_some() || self.looking.is_some() || self.sent
    }
}

#[cfg(not(target_arch = "wasm32"))]
use super::kubectl::{contexts, find, look};

#[cfg(target_arch = "wasm32")]
fn find() -> Option<PathBuf> {
    None
}

#[cfg(target_arch = "wasm32")]
fn contexts(_: &Path) -> Result<(Vec<String>, Option<String>), String> {
    Err(String::new())
}

#[cfg(target_arch = "wasm32")]
fn look(_: &Path, _: &str, _: &[String]) -> Result<Found, String> {
    Err(String::new())
}

