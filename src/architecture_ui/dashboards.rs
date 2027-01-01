//! The page with dashboards: tiles in a grid, with numbers of the landscape, how they were over time, lists, notes, and what other programs say. What a
//! number counts is in `architecture::dashboards`. Tiles are arranged with the mouse or with the keyboard.

use super::beside::{Then, What};
use super::dialogs::field;
use super::following::about;
use super::inspector::{Picked, head, pick, pick_from, search_pick};
use super::knowledge::shade;
use super::table::{cell, ground};
use super::{App, ArchitectureDialog, Page};
use crate::app::Dialog;
use crate::architecture::dashboards::{self, AnySource, COLUMNS, Dashboard, Facts, Got, Measure, Said, Show, Source, Tile, Tone, Unit, Why};
use crate::architecture::delivery::{Missing, Release, SPANS, main_environment};
use crate::architecture::runs::Look;
use crate::architecture::{Id, Kind, Model, Showing};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::model::{new_id, now_ms};
use crate::ui::{accent, bad, danger_item, first_button, icon_button, item, wrapped};
use egui::{Context, FontId, Key, Rect, RichText, Sense, Stroke, Ui, UiBuilder, Vec2, pos2, vec2};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap};
use std::hash::{Hash, Hasher};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError};

/// Tiles of different sizes.
pub(super) const DASHBOARDS: &str = "M3 3 L9 3 L9 11 L3 11 Z M12 3 L17 3 L17 7 L12 7 Z M12 10 L17 10 L17 17 L12 17 Z M3 14 L9 14 L9 17 L3 17 Z";
/// How high a row is, and how much is between two tiles.
const ROW: f32 = 62.0;
const GAP: f32 = 10.0;
/// Narrower than this, tiles are below each other.
const NARROW: f32 = 620.0;

/// What a server has of them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct There {
    pub all: Vec<Dashboard>,
    /// By the dashboard and the tile.
    answers: BTreeMap<String, Got>,
    numbers: BTreeMap<String, Vec<(i64, f64)>>,
    secrets: Vec<String>,
}

impl There {
    pub(super) fn read(v: &Value) -> There {
        There {
            all: serde_json::from_value(v["dashboards"].clone()).unwrap_or_default(), answers: serde_json::from_value(v["answers"].clone()).unwrap_or_default(), numbers: serde_json::from_value(v["numbers"].clone()).unwrap_or_default(),
            secrets: serde_json::from_value(v["secrets"].clone()).unwrap_or_default(),
        }
    }

    /// An answer that came for a tile. Gives whether that's all that it was.
    pub(super) fn hear(&mut self, v: &Value) -> bool {
        let (Some(d), Some(tile), Ok(g)) = (v["id"].as_str(), v["tile"].as_str(), serde_json::from_value::<Got>(v["answer"].clone())) else { return false };
        if v["answer"].is_null() {
            return false;
        }
        self.answers.insert(format!("{d}/{tile}"), g);
        true
    }
}

type Shown = Arc<HashMap<Id, Said>>;

/// A dashboard of a server that was changed here, until the server has it.
struct Mine {
    board: Dashboard,
    seen: Option<i64>,
    sent: bool,
    /// Whether it was changed since it was sent.
    more: bool,
    /// Tokens that go to the server once it has the tiles that they're for. Sooner it would take one for the address that was there before.
    tokens: Vec<(Id, Option<String>)>,
}

type Past = Arc<Vec<(i64, f64)>>;
type Answers = Vec<(Id, Got)>;

#[derive(Default)]
pub struct DashboardsPage {
    pub open: Option<Id>,
    /// Whether the tiles can be moved.
    pub arranging: bool,
    pub as_table: bool,
    /// The one that's moved or sized with the mouse, and by how much.
    drag: Option<(Id, Vec2, bool)>,
    chosen: Option<Id>,
    shown: Option<(u64, Shown)>,
    /// What's worked out from versions takes a while, so it's only done for other versions.
    past: HashMap<(u64, String), Past>,
    /// What other programs answered since the app was started. It's in no file.
    pub answers: HashMap<(u64, Id), Got>,
    asking: Option<(u64, usize, Receiver<Answers>)>,
    /// By the number of the project, as each has its own.
    mine: HashMap<u64, Mine>,
    renaming: Option<(Id, String, bool)>,
}

/// What a tile is to be.
pub struct TileDialog {
    board: Id,
    new: bool,
    pub tile: Tile,
    measure: Option<Measure>,
    text: String,
    address: String,
    query: String,
    path: String,
    hours: i64,
    look: String,
    bad: String,
    secret: String,
    forget: bool,
    fresh: bool,
    pub problem: Option<String>,
}

pub(super) fn measure_word(m: Measure) -> &'static str {
    match m {
        Measure::Objects => t("arch.objects", "Objects"),
        Measure::Connections => t("arch.connections", "Connections"),
        Measure::Findings => t("arch.findings", "Findings"),
        Measure::BrokenRules => t("arch.broken_rules", "Broken rules"),
        Measure::InCode => t("arch.d_in_code", "In the code"),
        Measure::HowOften => t("arch.n_often", "How often"),
        Measure::LeadTime => t("arch.n_lead", "From commit to live"),
        Measure::FailureRate => t("arch.n_wrong", "Failed or taken back"),
        Measure::TimeToRight => t("arch.n_mended", "Until it's right again"),
        Measure::Tasks => t("arch.d_tasks", "Open tasks"),
        Measure::Runs => t("arch.d_runs", "Runs otherwise than in the model"),
        Measure::Ready => t("arch.d_ready", "Ready of what runs"),
    }
}

fn show_word(s: Show) -> &'static str {
    match s {
        Show::Number => t("arch.d_number", "A number"),
        Show::Line => t("arch.d_line", "How it was over time"),
        Show::List => t("arch.d_list", "A list"),
        Show::Status => t("arch.d_status", "Whether it's fine"),
    }
}

pub(super) fn tone_word(tone: Tone) -> &'static str {
    match tone {
        Tone::Plain | Tone::Fine => t("arch.d_fine", "Fine"),
        Tone::Look => t("arch.d_look", "Worth a look"),
        Tone::Bad => t("arch.d_bad", "Bad"),
    }
}

fn tone_color(tone: Tone) -> &'static str {
    match tone {
        Tone::Plain => "#868e96",
        Tone::Fine => "#2f9e44",
        Tone::Look => "#e8590c",
        Tone::Bad => "#e03131",
    }
}

/// Another shape for each, so that it isn't only the color that tells them apart.
fn tone_icon(tone: Tone) -> &'static str {
    match tone {
        Tone::Plain | Tone::Fine => "O10 10 7.5 7.5 M6.5 10.2 L9 12.7 L13.6 7.6",
        Tone::Look => "M10 2 L18 10 L10 18 L2 10 Z M10 6.5 L10 11 M10 13 L10 13.4",
        Tone::Bad => "M10 2.5 L18 16.5 L2 16.5 Z M10 7.5 L10 11.8 M10 13.8 L10 14.2",
    }
}

fn missing_word(m: Missing) -> &'static str {
    super::delivery::missing_word(m)
}

fn why_word(w: &Why) -> String {
    match w {
        Why::Releases(m) => missing_word(*m).into(),
        Why::NoEnvironment => t("arch.r_no_environment", "Make an environment first, on the page Environments").into(),
        Why::NoRules => t("arch.d_no_rules", "There are no rules yet").into(),
        Why::NoCode => t("arch.d_no_code", "The code wasn't looked at yet").into(),
        Why::NoTasks => t("arch.d_no_tasks", "Tasks are between people, so there are only some on a server").into(),
        Why::NotLooked => t("arch.d_not_looked", "Nobody looked at what runs yet").into(),
        Why::Gone => t("arch.d_gone", "What it's about is gone").into(),
        Why::NotAsked => t("arch.d_not_asked", "It wasn't asked yet").into(),
        Why::NotShown => t("arch.d_not_shown", "It isn't shown here").into(),
        Why::Newer => t("arch.d_newer", "A newer version of the app made this").into(),
        Why::Failed(s) => s.clone(),
    }
}

/// A number as people read it.
pub(super) fn worded(n: f64, unit: &Unit) -> String {
    let whole = |n: f64| {
        let s = dashboards::short(n);
        // a gap after each three, which all languages understand
        let (sign, rest) = s.strip_prefix('-').map_or(("", s.as_str()), |r| ("-", r));
        let (a, b) = rest.split_once('.').map_or((rest, None), |x| (x.0, Some(x.1)));
        if a.len() <= 4 || !a.bytes().all(|b| b.is_ascii_digit()) {
            return s.clone();
        }
        let mut out = String::new();
        for (i, c) in a.chars().enumerate() {
            if i > 0 && (a.len() - i).is_multiple_of(3) {
                out.push('\u{202f}');
            }
            out.push(c);
        }
        format!("{sign}{out}{}", b.map(|b| format!(".{b}")).unwrap_or_default())
    };
    match unit {
        Unit::Count => whole(n),
        Unit::Percent => format!("{} %", dashboards::short((n * 10.0).round() / 10.0)),
        Unit::Time if n == 0.0 => "0".into(),
        Unit::Time => super::delivery::lasts(n as i64),
        Unit::PerWeek => fill("arch.n_a_week", "{n} a week", &[("n", &dashboards::short((n * 10.0).round() / 10.0))]),
        Unit::Own(u) => format!("{} {u}", whole(n)),
    }
}

fn title_of(m: &Model, tile: &Tile) -> String {
    if !tile.title.is_empty() {
        return tile.title.clone();
    }
    match tile.known() {
        Some(Source::Own { measure, .. }) => measure_word(*measure).into(),
        Some(Source::Note { .. }) => String::new(),
        Some(Source::Prometheus { query, .. }) => query.chars().take(60).collect(),
        Some(Source::Json { address, path }) => if path.is_empty() { host(address) } else { path.clone() },
        None => t("arch.d_newer_title", "Something newer").into(),
    }.chars().take(100).chain(tile.known().and_then(|s| dashboards::about(m, s)).map(|a| format!(" · {a}")).unwrap_or_default().chars()).collect()
}

fn host(a: &str) -> String {
    crate::architecture::webpage::host(a).unwrap_or_default()
}

fn date(ms: i64, hours: bool) -> String {
    chrono::DateTime::from_timestamp_millis(ms).map(|d| d.with_timezone(&chrono::Local).format(if hours { "%-d %b %H:%M" } else { "%-d %b" }).to_string()).unwrap_or_default()
}

// --------------------------------------------------------------- secrets on this computer

/// Tokens for what tiles ask from here, each encrypted so that only this user of the computer can read it. They're in no project.
#[derive(Default, Serialize, Deserialize)]
struct Secrets(BTreeMap<String, String>);

fn secret_name(project: &str, tile: &Tile) -> Option<String> {
    let a = tile.outside_address()?;
    let scheme = a.split("://").next()?;
    // only for the server that it was given for
    Some(format!("{project}/{} {scheme}://{}", tile.id, host(a)))
}

impl App {
    fn secrets_file(&self) -> Option<std::path::PathBuf> {
        self.data_folder().map(|d| d.join("tile-secrets.json"))
    }

    fn tile_secrets(&self) -> Secrets {
        self.secrets_file().and_then(|f| std::fs::read(f).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }

    /// Gives whether it could be kept. Without a place for secrets on this computer it can't.
    fn keep_tile_secret(&self, name: &str, secret: Option<&str>) -> bool {
        let mut all = self.tile_secrets();
        match secret {
            None => drop(all.0.remove(name)),
            Some(s) => match crate::secret::lock(s) {
                Some(l) => drop(all.0.insert(name.into(), l)),
                None => return false,
            },
        }
        let Some(f) = self.secrets_file() else { return secret.is_none() };
        serde_json::to_vec(&all).is_ok_and(|b| crate::app::write_file(&f, &b).is_ok())
    }

    // ------------------------------------------------------------------------ what there is

    /// All dashboards, as they are or as they were changed here just now.
    pub fn dashboards(&mut self) -> Option<Vec<Dashboard>> {
        if self.shared().is_none() {
            return self.session().map(|s| dashboards::to_show(&s.project().dashboards));
        }
        let mine = self.session().and_then(|s| self.architecture.dashboards.mine.get(&s.number())).map(|m| m.board.clone());
        let b = self.beside_mut()?;
        if b.dashboards.is_none() {
            b.want(What::Dashboards);
        }
        let mut all = b.dashboards.as_ref()?.all.clone();
        if let Some(d) = mine {
            match all.iter_mut().find(|x| x.id == d.id) {
                Some(x) => *x = d,
                None => all.push(d),
            }
        }
        all.sort_by(|a, b| a.order.total_cmp(&b.order).then(a.created.cmp(&b.created)).then_with(|| a.id.cmp(&b.id)));
        Some(all)
    }

    fn may_arrange(&self) -> bool {
        match self.shared() {
            Some(_) => self.may("change"),
            None => self.session().is_some_and(|s| *s.showing() == Showing::Current) && !self.view,
        }
    }

    fn put_dashboard(&mut self, label: &str, d: Dashboard) -> Result<(), String> {
        if self.shared().is_none() {
            return self.session_mut().map_or(Ok(()), |s| s.put_dashboard(label, d)).map_err(|e| e.message);
        }
        let d = dashboards::tidied(d)?;
        let there = self.there().and_then(|b| b.dashboards.as_ref()).and_then(|x| x.all.iter().find(|x| x.id == d.id)).map(|x| x.updated);
        let Some(number) = self.session().map(|s| s.number()) else { return Ok(()) };
        let all = &mut self.architecture.dashboards.mine;
        match all.get_mut(&number) {
            Some(m) if m.board.id == d.id => (m.board, m.more) = (d, true),
            Some(_) => return Err(t("arch.d_wait", "The last change is still on its way").into()),
            None => drop(all.insert(number, Mine { seen: there, board: d, sent: false, more: true, tokens: vec![] })),
        }
        Ok(())
    }

    /// Sends what was changed, one after the other, so that each goes on from the one before.
    pub(super) fn send_dashboards(&mut self, ctx: &Context) {
        let Some(answer) = self.beside_mut().map(|b| b.board_answer.take()) else { return };
        let Some(number) = self.session().map(|s| s.number()) else { return };
        let all = &mut self.architecture.dashboards.mine;
        let Some(m) = all.get_mut(&number) else { return };
        match answer {
            Some(Ok(v)) => {
                (m.sent, m.seen) = (false, v["updated"].as_i64());
                let board: Option<Dashboard> = serde_json::from_value(v).ok();
                let saved = board.as_ref().map(|d| d.id.clone());
                let mut tokens = vec![];
                if !m.more {
                    tokens = std::mem::take(&mut m.tokens);
                    all.remove(&number);
                }
                if let (Some(d), Some(b)) = (board, self.beside_mut()) {
                    // it's as good as there, so nothing jumps back until it's asked for again
                    if let Some(x) = &mut b.dashboards {
                        let x = Arc::make_mut(x);
                        x.all.retain(|o| o.id != d.id);
                        x.all.push(d);
                    }
                    b.want_again(What::Dashboards);
                }
                for (path, secret) in tokens.into_iter().filter_map(|(t, s)| Some((format!("/dashboards/{}/tiles/{t}/secret", saved.as_ref()?), s))) {
                    self.do_beside(ctx, "PUT", &path, json!({ "secret": secret }), Then::Again(What::Dashboards));
                }
            }
            Some(Err(e)) => {
                all.remove(&number);
                if let Some(b) = self.beside_mut() {
                    b.want_again(What::Dashboards);
                }
                self.tell(visual(&e));
                return;
            }
            None => {}
        }
        let Some(m) = self.architecture.dashboards.mine.get_mut(&number) else { return };
        if m.more && !m.sent {
            (m.sent, m.more) = (true, false);
            let (path, v) = (format!("/dashboards/{}", m.board.id), json!({ "dashboard": m.board, "seen": m.seen }));
            self.do_beside(ctx, "PUT", &path, v, Then::Board);
        }
    }

    fn delete_dashboard(&mut self, ctx: &Context, d: &Dashboard) {
        if self.shared().is_some() {
            if let Some(n) = self.session().map(|s| s.number()) {
                self.architecture.dashboards.mine.remove(&n);
            }
            return self.do_beside(ctx, "DELETE", &format!("/dashboards/{}", d.id), Value::Null, Then::Again(What::Dashboards));
        }
        if let Some(Err(e)) = self.session_mut().map(|s| s.delete_dashboard(&format!("Delete dashboard {}", d.name), &d.id)) {
            self.tell(e.message);
        }
    }

    // ------------------------------------------------------------------------- what they say

    /// What each tile shows, worked out once for each change.
    fn tiles_said(&mut self, d: &Dashboard) -> Shown {
        let of = |f: &dyn Fn(Measure) -> bool| d.tiles.iter().any(|t| matches!(t.known(), Some(Source::Own { measure, .. }) if f(*measure)));
        let releases: Arc<Vec<Release>> = if of(&|m| m.is_of_delivery() || m == Measure::Runs) { self.releases().unwrap_or_default() } else { Default::default() };
        let looks: Arc<Vec<Look>> = if of(&|m| matches!(m, Measure::Runs | Measure::Ready)) { self.looks().unwrap_or_default() } else { Default::default() };
        let tasks: Option<Vec<crate::architecture::talk::Thread>> = self.talk().filter(|_| of(&|m| m == Measure::Tasks)).map(|x| x.threads.values().filter(|t| t.task.is_some()).cloned().collect());
        let shared = self.shared_verdicts();
        let Some(s) = self.session() else { return Default::default() };
        let (number, look, g) = (s.number(), s.state(), s.graph().clone());
        // it's about the time until now, which goes on
        let minute = now_ms().div_euclid(60_000);
        let mut h = std::hash::DefaultHasher::new();
        (number, look, Arc::as_ptr(&g) as usize, if releases.is_empty() { 0 } else { Arc::as_ptr(&releases) as usize }, if looks.is_empty() { 0 } else { Arc::as_ptr(&looks) as usize }).hash(&mut h);
        (serde_json::to_string(&d.tiles).unwrap_or_default(), if of(&|m| m.is_of_delivery()) { minute } else { 0 }, shared.len()).hash(&mut h);
        tasks.iter().flatten().for_each(|t| (&t.id, t.revision).hash(&mut h));
        let there = self.there().and_then(|b| b.dashboards.clone());
        there.as_ref().map(|t| Arc::as_ptr(t) as usize).hash(&mut h);
        for t in &d.tiles {
            self.architecture.dashboards.answers.get(&(number, t.id.clone())).map(|g| g.time).hash(&mut h);
        }
        let key = h.finish();
        if let Some((k, l)) = &self.architecture.dashboards.shown
            && *k == key
        {
            return l.clone();
        }
        let Some(s) = self.session() else { return Default::default() };
        let m = s.model().clone();
        let versions = s.project().versions.clone();
        let current = *s.showing() == Showing::Current;
        let f = Facts { model: &m, graph: &g, releases: &releases, looks: &looks, tasks: tasks.as_deref(), shared: &shared, now: (minute + 1) * 60_000, today: chrono::Local::now().format("%Y-%m-%d").to_string() };
        let mut out = HashMap::new();
        for x in &d.tiles {
            let said = match x.known() {
                None => Said::no(Why::Newer),
                Some(Source::Note { .. }) => Said::default(),
                Some(src @ Source::Own { .. }) => {
                    let mut said = dashboards::own(&f, src);
                    if x.show == Show::Line && said.past.is_empty() && current {
                        let now = said.number.map(|n| (f.now, n));
                        let kept = x.kept_as().unwrap_or_default();
                        said.past = match &there {
                            Some(t) => dashboards::with_now(t.numbers.get(&kept).map(|l| &l[..]).unwrap_or_default(), now),
                            None => {
                                let mut h = std::hash::DefaultHasher::new();
                                (number, versions.iter().map(|v| &v.id).collect::<Vec<_>>(), shared.len()).hash(&mut h);
                                let key = (h.finish(), kept);
                                let all = &mut self.architecture.dashboards.past;
                                if all.len() > 200 {
                                    all.clear();
                                }
                                let l = all.entry(key).or_insert_with(|| Arc::new(dashboards::from_versions(&versions, src, &shared))).clone();
                                let mut l = l.to_vec();
                                l.extend(now);
                                l
                            }
                        };
                    }
                    said
                }
                Some(_) => match &there {
                    Some(t) => dashboards::outside(x, t.answers.get(&format!("{}/{}", d.id, x.id)), x.kept_as().and_then(|k| t.numbers.get(&k)).map(|l| &l[..]).unwrap_or_default()),
                    None => dashboards::outside(x, self.architecture.dashboards.answers.get(&(number, x.id.clone())), &[]),
                },
            };
            out.insert(x.id.clone(), said);
        }
        let out = Arc::new(out);
        self.architecture.dashboards.shown = Some((key, out.clone()));
        out
    }

    /// Asks other programs from this computer, for a file. It's only done once somebody saw which ones these are.
    fn ask_outside(&mut self, ctx: &Context, d: &Dashboard) {
        let Some((number, project)) = self.session().map(|s| (s.number(), s.project().id.clone())) else { return };
        let (secrets, now) = (self.tile_secrets(), now_ms());
        let all: Vec<(Tile, Option<String>)> = d.tiles.iter().filter(|t| t.is_outside()).map(|t| (t.clone(), secret_name(&project, t).and_then(|n| secrets.0.get(&n)).and_then(|l| crate::secret::unlock(l)))).collect();
        let n = all.len();
        self.architecture.dashboards.asking = Some((number, n, crate::ai::aside(ctx, move || {
            all.into_iter().map(|(t, token)| {
                let failed = |why: String| Got { time: now, trouble: Some(why), ..Default::default() };
                let safe = token.is_none() || t.outside_address().is_some_and(|a| a.starts_with("https://") || crate::ai::is_here(a));
                let g = match dashboards::question(&t, now) {
                    _ if !safe => failed(crate::lang::t("arch.d_unsafe", "The secret would be sent where others can read it. The address has to begin with https://").into()),
                    None => failed(String::new()),
                    Some(url) => match crate::shared::ask::page(&url, token.as_deref(), "application/json", dashboards::MOST_ANSWER, false) {
                        Ok(p) if p.cut => failed(crate::lang::t("arch.d_large", "The answer is larger than 1 MB").into()),
                        Ok(p) if (200..300).contains(&p.status) || p.status == 400 && matches!(t.known(), Some(Source::Prometheus { .. })) => dashboards::answer(&t, &String::from_utf8_lossy(&p.body), now),
                        Ok(p) => failed(fill("ask.status", "It answered with {status}", &[("status", &p.status.to_string())])),
                        Err(e) => failed(e),
                    },
                };
                (t.id, g)
            }).collect()
        })));
    }

    // ----------------------------------------------------------------------------- the page

    pub(super) fn dashboards_page(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        self.send_dashboards(&ctx);
        if let Some((number, _, r)) = &self.architecture.dashboards.asking {
            match r.try_recv() {
                Ok(l) => {
                    let n = *number;
                    self.architecture.dashboards.answers.extend(l.into_iter().map(|(i, g)| ((n, i), g)));
                    self.architecture.dashboards.asking = None;
                }
                Err(TryRecvError::Empty) => {}
                Err(_) => self.architecture.dashboards.asking = None,
            }
        }
        if self.shared().is_some() && self.there().is_none() {
            wrapped(ui, t("arch.d_not_there", "This server has no dashboards. A newer one does."), |t| t.weak());
            return;
        }
        let Some(all) = self.dashboards() else {
            ui.label(RichText::new(t("arch.asking", "Asking the server…")).weak());
            return;
        };
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        let may = self.may_arrange();
        if all.is_empty() {
            ui.add_space(50.0);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new(t("arch.d_none", "There are no dashboards yet")).size(17.0));
                ui.set_max_width(480.0);
                wrapped(ui, t("arch.d_none_about", "A dashboard has the numbers that matter here next to each other: findings, broken rules, how releases go, what runs, tasks, and what other programs say."), |t| t.weak());
                ui.add_space(8.0);
                if may && first_button(ui, t("arch.d_first", "Make one of what there is"), vec2(210.0, 30.0)).clicked() {
                    self.make_dashboard(&m, true);
                }
            });
            return;
        }
        let d = self.architecture.dashboards.open.as_ref().and_then(|o| all.iter().find(|d| d.id == *o)).unwrap_or(&all[0]).clone();
        self.dashboard_bar(ui, &m, &all, &d, may);
        ui.add_space(6.0);
        let said = self.tiles_said(&d);
        egui::ScrollArea::vertical().auto_shrink(false).id_salt(&d.id).show(ui, |ui| self.grid(ui, &m, &d, &said, may));
    }

    fn make_dashboard(&mut self, m: &Model, full: bool) {
        let (releases, looks) = (self.releases().is_some_and(|l| !l.is_empty()), self.looks().is_some_and(|l| !l.is_empty()));
        let tasks = self.talk().is_some();
        let n = self.dashboards().unwrap_or_default();
        let taken = |s: &str| n.iter().any(|d| crate::architecture::plain_name(&d.name) == s);
        let first = t("arch.overview", "Overview");
        let name = if taken(&crate::architecture::plain_name(first)) { crate::architecture::free_name(first, taken) } else { first.to_string() };
        let mut d = dashboards::example(m, &name, releases, looks, tasks, &mut new_id);
        if !full {
            d.tiles.clear();
        }
        d.order = n.iter().map(|d| d.order + 1.0).fold(0.0, f64::max);
        let id = d.id.clone();
        match self.put_dashboard(&format!("Add dashboard {name}"), d) {
            Ok(()) => {
                let p = &mut self.architecture.dashboards;
                (p.open, p.arranging) = (Some(id.clone()), !full);
                p.renaming = (!full).then_some((id, name, true));
            }
            Err(e) => self.tell(e),
        }
    }

    fn dashboard_bar(&mut self, ui: &mut Ui, m: &Model, all: &[Dashboard], d: &Dashboard, may: bool) {
        let ctx = ui.ctx().clone();
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
            for x in all {
                let on = x.id == d.id;
                let b = ui.selectable_label(on, visual(&x.name));
                b.widget_info(|| egui::WidgetInfo::selected(egui::Role::Tab, true, on, &x.name));
                if b.clicked() {
                    self.architecture.dashboards.open = Some(x.id.clone());
                }
            }
            if may && all.len() < dashboards::MOST_BOARDS && icon_button(ui, icons::PLUS, t("arch.d_new", "New dashboard"), false, true, 24.0, "").clicked() {
                self.make_dashboard(m, false);
            }
            ui.separator();
            ui.checkbox(&mut self.architecture.dashboards.as_table, t("arch.r_as_table", "As a table"));
            let outside: Vec<String> = d.tiles.iter().filter_map(|t| t.outside_address()).map(|a| a.to_string()).collect();
            if !outside.is_empty() {
                self.outside_button(ui, d, &outside);
            }
            if !may {
                return;
            }
            let on = self.architecture.dashboards.arranging;
            let b = ui.selectable_label(on, t("arch.d_arrange", "Arrange"));
            b.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, t("arch.d_arrange", "Arrange")));
            if b.on_hover_text(t("arch.d_arrange_about", "Drag tiles, or go to one with Tab and move it with the arrow keys. With Shift they change its size")).clicked() {
                self.architecture.dashboards.arranging = !on;
            }
            if ui.button(t("arch.d_add", "Add a tile…")).clicked() {
                self.ask_tile(d, None);
            }
            let b = icon_button(ui, icons::MORE, &fill("arch.more_about", "More for {name}", &[("name", &d.name)]), false, true, 26.0, "");
            egui::Popup::menu(&b).show(|ui| {
                ui.set_width(260.0);
                if item(ui, t("arch.rename", "Rename"), "") {
                    self.architecture.dashboards.renaming = Some((d.id.clone(), d.name.clone(), true));
                }
                if item(ui, if d.in_links { t("arch.d_not_in_links", "Take it out of links for others") } else { t("arch.d_in_links", "Show it in links for others") }, "") {
                    let n = Dashboard { in_links: !d.in_links, ..d.clone() };
                    if let Err(e) = self.put_dashboard(&format!("Change who sees {}", d.name), n) {
                        self.tell(e);
                    }
                }
                ui.separator();
                if danger_item(ui, t("arch.d_delete", "Delete this dashboard")) {
                    self.delete_dashboard(&ctx, d);
                }
            });
            if d.in_links {
                ui.label(RichText::new(t("arch.d_is_in_links", "Also in links")).size(12.0).weak()).on_hover_text(t("arch.d_links_about", "Only what's inside of a link is counted there, and tiles from outside, releases, tasks and what runs are left out"));
            }
        });
        let Some((id, name, mut fresh)) = self.architecture.dashboards.renaming.clone().filter(|r| r.0 == d.id) else { return };
        let mut name = name;
        ui.horizontal(|ui| {
            let e = ui.add(egui::TextEdit::singleline(&mut name).desired_width(260.0).char_limit(100).margin(egui::Margin::symmetric(8, 4)));
            e.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, t("arch.d_name", "Name of the dashboard")));
            if std::mem::take(&mut fresh) {
                e.request_focus();
            }
            let done = ui.button(t("buttons.save", "Save")).clicked() || e.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
            let no = ui.input(|i| i.key_pressed(Key::Escape)) || ui.button(t("buttons.cancel", "Cancel")).clicked();
            self.architecture.dashboards.renaming = Some((id, name.clone(), fresh));
            if done || no {
                self.architecture.dashboards.renaming = None;
            }
            if done && !name.trim().is_empty() && name != d.name
                && let Err(e) = self.put_dashboard(&format!("Rename {} to {}", d.name, name.trim()), Dashboard { name, ..d.clone() })
            {
                self.tell(e);
            }
        });
    }

    /// Asks other programs. From a computer it's told first which ones these are.
    fn outside_button(&mut self, ui: &mut Ui, d: &Dashboard, all: &[String]) {
        let ctx = ui.ctx().clone();
        if self.shared().is_some() {
            if self.may("change") && ui.button(t("arch.k_ask_now", "Ask now")).on_hover_text(t("arch.d_server_asks", "The server asks these every few minutes by itself")).clicked() {
                self.do_beside(&ctx, "POST", &format!("/dashboards/{}/ask", d.id), json!({}), Then::Nothing);
            }
            return;
        }
        if cfg!(target_arch = "wasm32") {
            ui.label(RichText::new(t("ask.browser", "A browser can't ask other servers")).size(12.0).weak());
            return;
        }
        let busy = self.architecture.dashboards.asking.is_some();
        let b = ui.add_enabled(!busy, egui::Button::new(t("arch.d_ask", "Ask other programs…")));
        egui::Popup::menu(&b).show(|ui| {
            ui.set_width(320.0);
            ui.label(RichText::new(t("arch.d_asks", "These are asked from this computer, once:")).size(12.5));
            for a in all.iter().collect::<std::collections::BTreeSet<_>>() {
                ui.add(egui::Label::new(RichText::new(visual(a)).size(12.5).monospace()).truncate());
            }
            if first_button(ui, t("arch.d_do_ask", "Ask them"), vec2(100.0, 26.0)).clicked() {
                self.ask_outside(&ctx, d);
                ui.close();
            }
        });
        if busy {
            ui.spinner();
        }
    }

    fn grid(&mut self, ui: &mut Ui, m: &Model, d: &Dashboard, said: &Shown, may: bool) {
        let wide = ui.available_width() - 14.0;
        let narrow = wide < NARROW;
        let arranging = self.architecture.dashboards.arranging && may && !narrow;
        let one = (wide + GAP) / COLUMNS as f32;
        // how it would be if it were let go of now
        let mut tiles = d.tiles.clone();
        let drag = self.architecture.dashboards.drag.clone().filter(|_| arranging);
        if let Some((id, by, size)) = &drag
            && let Some(i) = tiles.iter().position(|t| t.id == *id)
        {
            let (x, y) = ((by.x / one).round() as i32, (by.y / (ROW + GAP)).round() as i32);
            let plus = |a: u32, b: i32| (a as i32 + b).max(0) as u32;
            let t = &mut tiles[i];
            if *size {
                (t.w, t.h) = (plus(t.w, x).clamp(2, COLUMNS - t.x), plus(t.h, y).max(1));
            } else {
                (t.x, t.y) = (plus(t.x, x), plus(t.y, y));
            }
            dashboards::arrange(&mut tiles, Some(id));
        }
        if d.tiles.is_empty() {
            ui.add_space(30.0);
            ui.label(RichText::new(t("arch.d_empty", "There's nothing on it yet. Add a tile.")).weak());
            return;
        }
        let rows = tiles.iter().map(|t| t.y + t.h).max().unwrap_or(0);
        let order = dashboards::in_order(&tiles);
        let high = if narrow { order.iter().map(|i| tiles[*i].h as f32 * (ROW + GAP)).sum() } else { rows as f32 * (ROW + GAP) };
        let (_, all) = ui.allocate_space(vec2(wide, high + if arranging { ROW * 2.0 } else { 0.0 }));
        let mut down = 0.0;
        let mut deed = None;
        for i in order {
            let t = &tiles[i];
            let r = if narrow {
                let r = Rect::from_min_size(all.min + vec2(0.0, down), vec2(wide, t.h as f32 * (ROW + GAP) - GAP));
                down += t.h as f32 * (ROW + GAP);
                r
            } else {
                Rect::from_min_size(all.min + vec2(t.x as f32 * one, t.y as f32 * (ROW + GAP)), vec2(t.w as f32 * one - GAP, t.h as f32 * (ROW + GAP) - GAP))
            };
            if !ui.is_rect_visible(r) && drag.is_none() {
                continue;
            }
            let none = Said::default();
            let mut child = ui.new_child(UiBuilder::new().max_rect(r).id_salt(&t.id));
            if let Some(x) = self.tile(&mut child, m, t, said.get(&t.id).unwrap_or(&none), r, arranging) {
                deed = Some((t.id.clone(), x));
            }
        }
        match deed {
            Some((id, Deed::Edit)) => self.ask_tile(d, d.tiles.iter().find(|t| t.id == id)),
            Some((id, Deed::Delete)) => {
                let mut n = d.clone();
                n.tiles.retain(|t| t.id != id);
                if let Err(e) = self.put_dashboard("Take a tile away", n) {
                    self.tell(e);
                }
            }
            Some((id, Deed::Nudge(by, size))) => {
                let mut n = d.clone();
                dashboards::nudge(&mut n.tiles, &id, by, size);
                if n.tiles != d.tiles && let Err(e) = self.put_dashboard("Arrange tiles", n) {
                    self.tell(e);
                }
            }
            Some((id, Deed::Drag(by, size))) => {
                let was = self.architecture.dashboards.drag.take().filter(|d| d.0 == id).map_or(Vec2::ZERO, |d| d.1);
                self.architecture.dashboards.drag = Some((id, was + by, size));
            }
            Some((_, Deed::Drop)) => {
                self.architecture.dashboards.drag = None;
                if tiles != d.tiles && let Err(e) = self.put_dashboard("Arrange tiles", Dashboard { tiles, ..d.clone() }) {
                    self.tell(e);
                }
            }
            Some((_, Deed::Show(o))) => self.show_row(Kind::Object, &o),
            Some((_, Deed::Page(p))) => self.turn_to(p),
            Some((_, Deed::Open(l))) => self.ask_open(&l),
            None => {}
        }
    }

    /// One of them. Gives what was done with it.
    fn tile(&mut self, ui: &mut Ui, m: &Model, tile: &Tile, s: &Said, r: Rect, arranging: bool) -> Option<Deed> {
        let v = ui.visuals().clone();
        let title = title_of(m, tile);
        let tone = dashboards::tone(tile, s);
        let value = s.word.clone().filter(|_| s.number.is_none()).or_else(|| s.number.map(|n| worded(n, &s.unit)));
        let label = match (&s.why, &value) {
            (Some(w), _) => format!("{title}: {}", why_word(w)),
            (_, Some(x)) => format!("{title}: {x}{}", tone.filter(|_| tile.show == Show::Status).map(|t| format!(", {}", tone_word(t))).unwrap_or_default()),
            _ => title.clone(),
        };
        let mut deed = None;
        let chosen = self.architecture.dashboards.chosen.as_ref() == Some(&tile.id) && arranging;
        let dragged = self.architecture.dashboards.drag.as_ref().is_some_and(|d| d.0 == tile.id);
        let line = if chosen || dragged { Stroke::new(1.5, accent(v.dark_mode)) } else { v.window_stroke };
        ui.painter().rect(r, 8.0, v.extreme_bg_color, line, egui::StrokeKind::Inside);
        let id = ui.scope_id().with("tile");
        let whole = ui.interact(r, id, if arranging { Sense::click_and_drag() } else { Sense::hover() });
        whole.widget_info(|| egui::WidgetInfo::labeled(if arranging { egui::Role::Button } else { egui::Role::Label }, true, &label));
        let inner = r.shrink(12.0);
        let mut top = inner.top();
        if !title.is_empty() {
            let room = if arranging { 52.0 } else { 0.0 };
            cell(ui.painter(), Rect::from_min_max(pos2(inner.left(), top), pos2(inner.right() - room, top + 16.0)), &visual(&title), v.weak_text_color(), 12.5);
            top += 20.0;
        }
        let body = Rect::from_min_max(pos2(inner.left(), top), inner.max);
        let inside = match (&tile.source, &s.why) {
            (AnySource::Known(Source::Note { text }), _) => {
                let blocks = self.read_text(text);
                let mut c = ui.new_child(UiBuilder::new().max_rect(body).id_salt("note"));
                let open = egui::ScrollArea::vertical().auto_shrink(false).show(&mut c, |ui| super::docs::show_blocks(ui, &blocks)).inner;
                open.map(Deed::Open)
            }
            (_, Some(w)) => {
                let color = if matches!(w, Why::Failed(_)) { bad(ui) } else { v.text_color() };
                let mut job = egui::text::LayoutJob::simple(visual(&why_word(w)), FontId::proportional(13.0), color, body.width());
                job.wrap.max_rows = ((body.height() / 17.0) as usize).max(1);
                let g = ui.painter().layout_job(job);
                ui.painter().galley(body.min, g, color);
                None
            }
            _ => match tile.show {
                Show::Number => self.number_tile(ui, tile, s, value.as_deref(), body),
                Show::Status => self.status_tile(ui, tile, s, value.as_deref(), tone, body),
                Show::Line => {
                    self.line_tile(ui, s, value.as_deref(), body);
                    None
                }
                Show::List => self.list_tile(ui, s, body),
            },
        };
        deed = deed.or(inside.filter(|_| !arranging));
        if !arranging {
            return deed;
        }
        // above all else of it, so that it's what's taken hold of
        let whole = ui.interact(r, id.with("whole"), Sense::click_and_drag());
        whole.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, chosen, fill("arch.d_tile", "Tile {name}", &[("name", &title)])));
        if whole.clicked() || whole.drag_started() {
            whole.request_focus();
        }
        if whole.has_focus() {
            self.architecture.dashboards.chosen = Some(tile.id.clone());
            // the arrows are for the tile and don't lead to another one
            ui.memory_mut(|m| m.set_focus_lock_filter(whole.id, egui::EventFilter { horizontal_arrows: true, vertical_arrows: true, ..Default::default() }));
            // while something has the keyboard, the app leaves it alone
            let back = ui.input(|i| i.modifiers.command && i.key_pressed(Key::Z)).then(|| ui.input(|i| i.modifiers.shift));
            if let Some(redo) = back {
                if redo { self.redo() } else { self.undo() }
                return None;
            }
            let (size, key) = ui.input(|i| (i.modifiers.shift, [Key::ArrowLeft, Key::ArrowRight, Key::ArrowUp, Key::ArrowDown, Key::Enter, Key::Delete].into_iter().find(|k| i.key_pressed(*k))));
            deed = match key {
                Some(Key::ArrowLeft) => Some(Deed::Nudge((-1, 0), size)),
                Some(Key::ArrowRight) => Some(Deed::Nudge((1, 0), size)),
                Some(Key::ArrowUp) => Some(Deed::Nudge((0, -1), size)),
                Some(Key::ArrowDown) => Some(Deed::Nudge((0, 1), size)),
                Some(Key::Enter) => Some(Deed::Edit),
                Some(Key::Delete) => Some(Deed::Delete),
                _ => None,
            };
        }
        if whole.dragged() {
            deed = Some(Deed::Drag(whole.drag_delta(), false));
        }
        if whole.drag_stopped() {
            deed = Some(Deed::Drop);
        }
        if whole.hovered() || dragged {
            ui.ctx().set_cursor_icon(if dragged { egui::CursorIcon::Grabbing } else { egui::CursorIcon::Grab });
        }
        let corner = Rect::from_min_max(r.max - vec2(18.0, 18.0), r.max);
        let grip = ui.interact(corner, id.with("grip"), Sense::drag());
        let ink = if grip.hovered() { accent(v.dark_mode) } else { v.weak_text_color() };
        for k in [5.0, 9.0, 13.0] {
            ui.painter().line_segment([r.max - vec2(k, 4.0), r.max - vec2(4.0, k)], Stroke::new(1.2, ink));
        }
        if grip.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeNwSe);
        }
        if grip.dragged() {
            deed = Some(Deed::Drag(grip.drag_delta(), true));
        }
        if grip.drag_stopped() {
            deed = Some(Deed::Drop);
        }
        let mut c = ui.new_child(UiBuilder::new().max_rect(Rect::from_min_size(pos2(inner.right() - 46.0, inner.top() - 4.0), vec2(48.0, 22.0))).layout(egui::Layout::left_to_right(egui::Align::Center)).id_salt("deeds"));
        c.spacing_mut().item_spacing.x = 2.0;
        if icon_button(&mut c, icons::PENCIL, &fill("arch.h_edit", "Change {name}", &[("name", &title)]), false, true, 22.0, "").clicked() {
            deed = Some(Deed::Edit);
        }
        if icon_button(&mut c, icons::DELETE, &fill("arch.h_delete", "Delete {name}", &[("name", &title)]), false, true, 22.0, "").clicked() {
            deed = Some(Deed::Delete);
        }
        deed
    }

    /// What's below a number: of how many it is, or since when it's known.
    fn below_number(&self, tile: &Tile, s: &Said) -> String {
        let n = |k: &'static str, text: &'static str| s.of.map(|(a, b)| fill(k, text, &[("n", &a.to_string()), ("all", &b.to_string())]));
        let when = || s.time.map(super::history::when);
        match tile.known() {
            Some(Source::Own { measure, .. }) => match measure {
                Measure::BrokenRules => n("arch.d_rules_kept", "{n} of {all} rules are kept"),
                Measure::InCode => n("arch.d_found", "{n} of {all} were found"),
                Measure::LeadTime | Measure::TimeToRight => n("arch.r_known_of", "known of {n} of {all}"),
                Measure::FailureRate => n("arch.r_n_wrong", "{n} of {all}"),
                Measure::Ready | Measure::Runs => [n("arch.r_n_wrong", "{n} of {all}").filter(|_| *measure == Measure::Ready), when()].into_iter().flatten().reduce(|a, b| format!("{a}, {b}")),
                _ => None,
            },
            _ => [tile.outside_address().map(host), when()].into_iter().flatten().reduce(|a, b| format!("{a}, {b}")),
        }.unwrap_or_default()
    }

    fn number_tile(&mut self, ui: &mut Ui, tile: &Tile, s: &Said, value: Option<&str>, r: Rect) -> Option<Deed> {
        let v = ui.visuals().clone();
        let text = value.unwrap_or("–");
        // in as large letters as there's room for
        let mut size = (r.height() * 0.5).clamp(18.0, 34.0);
        while size > 13.0 && ui.painter().layout_no_wrap(visual(text), FontId::proportional(size), v.text_color()).size().x > r.width() {
            size -= 1.0;
        }
        cell(ui.painter(), Rect::from_min_size(r.min, vec2(r.width(), size * 1.3)), &visual(text), v.text_color(), size);
        let y = r.top() + size * 1.3 + 2.0;
        cell(ui.painter(), Rect::from_min_max(pos2(r.left(), y), pos2(r.right(), y + 16.0)), &visual(&self.below_number(tile, s)), v.weak_text_color(), 12.0);
        self.tile_leads(ui, tile, r)
    }

    fn status_tile(&mut self, ui: &mut Ui, tile: &Tile, s: &Said, value: Option<&str>, tone: Option<Tone>, r: Rect) -> Option<Deed> {
        let v = ui.visuals().clone();
        let tone = tone.unwrap_or_default();
        let side = (r.height() * 0.5).clamp(20.0, 34.0);
        let at = Rect::from_min_size(r.min + vec2(0.0, 2.0), vec2(side, side));
        if tone == Tone::Plain {
            return self.number_tile(ui, tile, s, value, r);
        }
        icons::paint(ui.painter(), at, tone_icon(tone), shade(tone_color(tone), v.dark_mode), 1.8);
        let text = Rect::from_min_max(pos2(at.right() + 10.0, r.top()), pos2(r.right(), at.bottom() + 2.0));
        cell(ui.painter(), text.with_max_y(text.top() + 20.0), tone_word(tone), v.text_color(), 15.0);
        cell(ui.painter(), text.with_min_y(text.top() + 19.0), &visual(value.unwrap_or("–")), v.text_color(), 13.0);
        let y = at.bottom() + 5.0;
        cell(ui.painter(), Rect::from_min_max(pos2(r.left(), y), pos2(r.right(), y + 16.0)), &visual(&self.below_number(tile, s)), v.weak_text_color(), 12.0);
        self.tile_leads(ui, tile, r)
    }

    /// A click on a number leads to the page that it's from.
    fn tile_leads(&mut self, ui: &mut Ui, tile: &Tile, r: Rect) -> Option<Deed> {
        let Some(Source::Own { measure, .. }) = tile.known() else { return None };
        let page = match measure {
            Measure::Objects => Page::Objects,
            Measure::Connections => Page::Connections,
            Measure::Findings | Measure::BrokenRules => Page::Findings,
            Measure::InCode => Page::Code,
            Measure::Tasks => Page::Comments,
            Measure::Runs | Measure::Ready => Page::Environments,
            _ => Page::Releases,
        };
        if self.architecture.dashboards.arranging {
            return None;
        }
        let resp = ui.interact(r, ui.scope_id().with("leads"), Sense::click());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, fill("arch.d_leads", "{name}: go there", &[("name", measure_word(*measure))])));
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if !resp.clicked() {
            return None;
        }
        match measure {
            Measure::BrokenRules => self.architecture.findings.rules = true,
            Measure::Findings => self.architecture.findings.rules = false,
            Measure::Runs | Measure::Ready => self.architecture.runs.on = true,
            m if m.is_of_delivery() => self.architecture.delivery.tab = super::delivery::Tab::Numbers,
            _ => {}
        }
        Some(Deed::Page(page))
    }

    /// One line over time, with what it was at the place that's pointed at.
    fn line_tile(&mut self, ui: &mut Ui, s: &Said, value: Option<&str>, r: Rect) {
        let v = ui.visuals().clone();
        let weak = v.weak_text_color();
        cell(ui.painter(), Rect::from_min_size(r.min, vec2(r.width(), 26.0)), &visual(value.unwrap_or("–")), v.text_color(), 20.0);
        let r = r.with_min_y(r.top() + 30.0);
        let all = &s.past;
        if all.len() < 2 {
            let why = if self.shared().is_some() { t("arch.d_one_day", "There's a line once it was noted on two days") } else { t("arch.d_one_version", "There's a line once it's known from before, such as from a version that was kept") };
            let mut job = egui::text::LayoutJob::simple(why.into(), FontId::proportional(12.5), weak, r.width());
            job.wrap.max_rows = 3;
            let g = ui.painter().layout_job(job);
            ui.painter().galley(r.min, g, weak);
            return;
        }
        let (first, last) = (all[0].0, all[all.len() - 1].0);
        let hours = last - first < 4 * 24 * 60 * 60 * 1000;
        if self.architecture.dashboards.as_table {
            let mut c = ui.new_child(UiBuilder::new().max_rect(r).id_salt("numbers"));
            egui::ScrollArea::vertical().auto_shrink(false).show_rows(&mut c, 17.0, all.len(), |ui, seen| {
                for i in seen {
                    let (t, n) = all[all.len() - 1 - i];
                    ui.horizontal(|ui| {
                        ui.add_sized([110.0, 15.0], egui::Label::new(RichText::new(date(t, hours)).size(12.0).weak()));
                        ui.label(RichText::new(worded(n, &s.unit)).size(12.5));
                    });
                }
            });
            return;
        }
        let (mut low, mut high) = all.iter().fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(p.1), b.max(p.1)));
        // what never goes below nought is measured from there, or small changes look large
        if low >= 0.0 {
            low = 0.0;
        }
        if high - low < 1e-9 {
            high = low + 1.0;
        }
        let small = |n: f64| worded(n, &if matches!(s.unit, Unit::PerWeek | Unit::Own(_)) { Unit::Count } else { s.unit.clone() });
        let (a, b) = (small(high), small(low));
        let ink = |s: &str| ui.painter().layout_no_wrap(visual(s), FontId::proportional(10.5), weak);
        let (ga, gb) = (ink(&a), ink(&b));
        let side = ga.size().x.max(gb.size().x).min(r.width() * 0.3) + 6.0;
        let plot = Rect::from_min_max(pos2(r.left() + side, r.top() + 5.0), pos2(r.right() - 5.0, r.bottom() - 16.0));
        if plot.height() < 12.0 || plot.width() < 40.0 {
            return;
        }
        let grid = Stroke::new(1.0, v.widgets.noninteractive.bg_stroke.color);
        ui.painter().hline(plot.x_range(), plot.bottom(), grid);
        ui.painter().hline(plot.x_range(), plot.top(), Stroke::new(1.0, grid.color.gamma_multiply(0.6)));
        ui.painter().galley(pos2(plot.left() - 6.0 - ga.size().x, plot.top() - ga.size().y / 2.0), ga, weak);
        ui.painter().galley(pos2(plot.left() - 6.0 - gb.size().x, plot.bottom() - gb.size().y / 2.0), gb, weak);
        let at = |p: &(i64, f64)| {
            let x = (p.0 - first) as f64 / ((last - first) as f64).max(1.0);
            pos2(plot.left() + plot.width() * x as f32, plot.bottom() - plot.height() * ((p.1 - low) / (high - low)) as f32)
        };
        let color = accent(v.dark_mode);
        ui.painter().add(egui::Shape::line(all.iter().map(at).collect(), Stroke::new(2.0, color)));
        let dot = |ui: &Ui, p: egui::Pos2| {
            ui.painter().circle_filled(p, 6.0, v.extreme_bg_color);
            ui.painter().circle_filled(p, 4.0, color);
        };
        dot(ui, at(&all[all.len() - 1]));
        let under = Rect::from_min_max(pos2(plot.left(), plot.bottom() + 2.0), r.max);
        cell(ui.painter(), under, &date(first, hours), weak, 10.5);
        let g = ui.painter().layout_no_wrap(date(last, hours), FontId::proportional(10.5), weak);
        ui.painter().galley(pos2(plot.right() + 5.0 - g.size().x, under.center().y - g.size().y / 2.0), g, weak);
        let resp = ui.interact(plot.expand(6.0), ui.scope_id().with("plot"), Sense::hover());
        let from = fill("arch.d_line_label", "From {from} on {first} to {to} on {last}", &[("from", &worded(all[0].1, &s.unit)), ("first", &date(first, hours)), ("to", &worded(all[all.len() - 1].1, &s.unit)), ("last", &date(last, hours))]);
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, &from));
        if let Some(x) = resp.hover_pos() {
            let near = all.iter().min_by(|a, b| (at(a).x - x.x).abs().total_cmp(&(at(b).x - x.x).abs())).copied().unwrap_or(all[0]);
            let p = at(&near);
            ui.painter().vline(p.x, plot.y_range(), Stroke::new(1.0, weak));
            dot(ui, p);
            resp.on_hover_text_at_pointer(format!("{}\n{}", date(near.0, hours), worded(near.1, &s.unit)));
        }
    }

    fn list_tile(&mut self, ui: &mut Ui, s: &Said, r: Rect) -> Option<Deed> {
        let v = ui.visuals().clone();
        if s.lines.is_empty() {
            cell(ui.painter(), Rect::from_min_size(r.min, vec2(r.width(), 18.0)), t("arch.d_nothing", "Nothing"), v.weak_text_color(), 13.0);
            return None;
        }
        let mut deed = None;
        let mut c = ui.new_child(UiBuilder::new().max_rect(r.expand2(vec2(4.0, 0.0))).id_salt("list"));
        let more = s.all.saturating_sub(s.lines.len());
        egui::ScrollArea::vertical().auto_shrink(false).show(&mut c, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for (i, l) in s.lines.iter().enumerate() {
                let text = super::findings::said(&l.text);
                let (_, r) = ui.allocate_space(vec2(ui.available_width() - 8.0, 22.0));
                if !ui.is_rect_visible(r) {
                    continue;
                }
                let about = super::findings::said(&l.about);
                let label = if about.is_empty() { text.clone() } else { format!("{text}, {about}") };
                let clicked = if l.object.is_some() && !self.architecture.dashboards.arranging {
                    ground(ui, r, &i.to_string(), &label, false).clicked()
                } else {
                    ui.interact(r, ui.scope_id().with(("line", i)), Sense::hover()).widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &label));
                    false
                };
                let r = r.shrink2(vec2(4.0, 0.0));
                let mut left = r.left();
                if s.lines.iter().any(|l| l.tone != Tone::Plain) {
                    if l.tone != Tone::Plain {
                        icons::paint(ui.painter(), Rect::from_center_size(pos2(left + 6.0, r.center().y), vec2(13.0, 13.0)), tone_icon(l.tone), shade(tone_color(l.tone), v.dark_mode), 1.3);
                    }
                    left += 19.0;
                }
                let g = ui.painter().layout_no_wrap(visual(&about.chars().take(40).collect::<String>()), FontId::proportional(12.0), v.weak_text_color());
                let right = r.right() - g.size().x.min(r.width() * 0.4);
                cell(ui.painter(), Rect::from_min_max(pos2(left, r.top()), pos2(right - 8.0, r.bottom())), &visual(&text), v.text_color(), 13.0);
                ui.painter().with_clip_rect(Rect::from_min_max(pos2(right, r.top()), r.max)).galley(pos2(right, r.center().y - g.size().y / 2.0), g, v.weak_text_color());
                if clicked {
                    deed = l.object.clone().map(Deed::Show);
                }
            }
            if more > 0 {
                ui.label(RichText::new(fill("arch.n_more", "{n} more", &[("n", &more.to_string())])).size(12.0).weak());
            }
        });
        deed
    }

    // --------------------------------------------------------------------- what a tile is to be

    fn ask_tile(&mut self, d: &Dashboard, was: Option<&Tile>) {
        let new = was.is_none();
        let tile = was.cloned().unwrap_or_else(|| Tile::new(new_id(), Source::Own { measure: Measure::Findings, domain: None, environment: None, weeks: None }, Show::Number));
        let n = |v: Option<f64>| v.map(dashboards::short).unwrap_or_default();
        let mut x = TileDialog {
            board: d.id.clone(), new, measure: None, text: String::new(), address: String::new(), query: String::new(), path: String::new(), hours: 24, look: n(tile.look), bad: n(tile.bad), secret: String::new(), forget: false, fresh: true, problem: None,
            tile,
        };
        match x.tile.known().cloned() {
            Some(Source::Own { measure, .. }) => x.measure = Some(measure),
            Some(Source::Note { text }) => x.text = text,
            Some(Source::Prometheus { address, query, hours }) => (x.address, x.query, x.hours) = (address, query, hours.unwrap_or(24).into()),
            Some(Source::Json { address, path }) => (x.address, x.path) = (address, path),
            None => return self.tell(t("arch.d_newer", "A newer version of the app made this")),
        }
        self.dialog = Some(Dialog::Architecture(ArchitectureDialog::Tile(Box::new(x))));
    }

    /// Returns whether it stays open.
    pub(super) fn tile_dialog(&mut self, ui: &mut Ui, x: &mut TileDialog) -> bool {
        ui.set_width(460.0);
        let Some(m) = self.session().map(|s| s.current().clone()) else { return false };
        ui.heading(if x.new { t("arch.d_new_tile", "New tile") } else { t("arch.d_edit_tile", "Change this tile") });
        let kind = match x.tile.known() {
            Some(Source::Note { .. }) => "note".to_string(),
            Some(Source::Prometheus { .. }) => "prometheus".into(),
            Some(Source::Json { .. }) => "json".into(),
            _ => x.measure.unwrap_or(Measure::Findings).id().to_string(),
        };
        let mut all: Vec<(String, String)> = Measure::ALL.into_iter().filter(|m| *m != Measure::Tasks || self.shared().is_some() || x.measure == Some(*m)).map(|m| (m.id().to_string(), measure_word(m).to_string())).collect();
        // only an admin has a server ask somewhere, and a note is nobody's business
        let asks = self.shared().is_none() || self.may("manage") || x.tile.is_outside();
        all.push(("note".into(), t("arch.d_note", "A note").into()));
        if asks {
            all.push(("prometheus".into(), t("arch.d_prometheus", "Prometheus: what it answers to a query").into()));
            all.push(("json".into(), t("arch.d_json", "Any address that answers with JSON").into()));
        }
        let label = t("arch.d_what", "What it tells about");
        head(ui, label);
        if let Some(Picked::One(k)) = pick_from(ui, "tile what", label, Some(&kind), label, all, (false, false)) {
            let (source, measure) = match k.as_str() {
                "note" => (Source::Note { text: x.text.clone() }, None),
                "prometheus" => (Source::Prometheus { address: String::new(), query: String::new(), hours: None }, None),
                "json" => (Source::Json { address: String::new(), path: String::new() }, None),
                k => {
                    let measure = Measure::ALL.into_iter().find(|m| m.id() == k).unwrap_or(Measure::Objects);
                    (Source::Own { measure, domain: None, environment: None, weeks: None }, Some(measure))
                }
            };
            (x.tile.source, x.measure) = (AnySource::Known(source), measure);
            if measure.is_some_and(|m| x.tile.show == Show::List && !m.has_list()) {
                x.tile.show = Show::Number;
            }
            if x.new {
                (x.tile.w, x.tile.h) = x.tile.known().map(|s| dashboards::usual(s, x.tile.show)).unwrap_or((3, 2));
            }
        }
        let is_note = matches!(x.tile.known(), Some(Source::Note { .. }));
        let mut fresh = x.fresh;
        field(ui, t("arch.d_title", "Title (can be left out)"), &mut x.tile.title, Some(&mut fresh));
        x.fresh = fresh;
        if !is_note {
            let label = t("arch.d_show", "Shown as");
            head(ui, label);
            let all: Vec<(Show, String)> = Show::ALL.into_iter().filter(|s| *s != Show::List || x.measure.is_none_or(Measure::has_list)).map(|s| (s, show_word(s).to_string())).collect();
            if let Some(s) = pick(ui, "tile show", label, &x.tile.show, &all) {
                x.tile.show = s;
                if x.new {
                    (x.tile.w, x.tile.h) = x.tile.known().map(|k| dashboards::usual(k, s)).unwrap_or((3, 2));
                }
            }
        }
        match &mut x.tile.source {
            AnySource::Known(Source::Own { measure, domain, environment, weeks }) => {
                let measure = *measure;
                if measure.has_domain() && m.domains.len() > 1 {
                    let label = t("arch.d_domain", "Only in the domain");
                    head(ui, label);
                    let all = m.domains.values().map(|d| (d.id.clone(), d.name.clone())).collect();
                    match search_pick(ui, "tile domain", label, domain.as_ref(), t("arch.d_everywhere", "All of the landscape"), all, false) {
                        Some(Picked::One(d)) => *domain = Some(d),
                        Some(Picked::Nothing) => *domain = None,
                        _ => {}
                    }
                }
                if measure.has_environment() && !m.environments.is_empty() {
                    let label = t("arch.environment", "Environment");
                    head(ui, label);
                    let all: Vec<(Id, String)> = m.environments_in_order().iter().map(|e| (e.id.clone(), e.name.clone())).collect();
                    let now = environment.clone().or_else(|| main_environment(&m)).unwrap_or_default();
                    if let Some(e) = pick(ui, "tile environment", label, &now, &all) {
                        *environment = Some(e);
                    }
                }
                if measure.is_of_delivery() {
                    let label = t("arch.r_how_long", "How long back");
                    head(ui, label);
                    let all: Vec<(i64, String)> = SPANS.iter().map(|s| (s.0, fill("arch.r_weeks", "{n} weeks", &[("n", &s.0.to_string())]))).collect();
                    if let Some(w) = pick(ui, "tile weeks", label, &weeks.unwrap_or(13), &all) {
                        *weeks = Some(w);
                    }
                }
            }
            AnySource::Known(Source::Note { .. }) => {
                let label = t("arch.d_note_text", "Text, as Markdown");
                ui.label(RichText::new(label).size(12.0));
                ui.add(egui::TextEdit::multiline(&mut x.text).desired_rows(6).desired_width(f32::INFINITY).char_limit(10_000)).widget_info(|| egui::WidgetInfo::labeled(egui::Role::MultilineTextInput, true, label));
            }
            AnySource::Known(Source::Prometheus { .. }) => {
                field(ui, t("arch.d_prometheus_address", "Address, such as https://prometheus.example.com"), &mut x.address, None);
                let label = t("arch.d_query", "Query (PromQL)");
                ui.label(RichText::new(label).size(12.0));
                ui.add(egui::TextEdit::multiline(&mut x.query).desired_rows(2).desired_width(f32::INFINITY).font(egui::TextStyle::Monospace).hint_text("sum(up)")).widget_info(|| egui::WidgetInfo::labeled(egui::Role::MultilineTextInput, true, label));
                if x.tile.show == Show::Line {
                    let label = t("arch.r_how_long", "How long back");
                    head(ui, label);
                    let all: Vec<(i64, String)> = [1, 6, 24, 72, 168, 720].into_iter().map(|n| (n, super::delivery::lasts(n * 3_600_000))).collect();
                    if let Some(n) = pick(ui, "tile hours", label, &x.hours, &all) {
                        x.hours = n;
                    }
                }
            }
            AnySource::Known(Source::Json { .. }) => {
                field(ui, t("arch.d_json_address", "Address"), &mut x.address, None);
                field(ui, t("arch.d_path", "Where in the answer, such as data.items[0].count"), &mut x.path, None);
            }
            AnySource::Newer(_) => {}
        }
        if x.tile.is_outside() {
            field(ui, t("arch.d_unit", "What's behind the number, such as ms"), &mut x.tile.unit, None);
            self.secret_field(ui, x);
        }
        if x.tile.show == Show::Status && !is_note {
            ui.columns(2, |c| {
                field(&mut c[0], t("arch.d_look_from", "Worth a look from"), &mut x.look, None);
                field(&mut c[1], t("arch.d_bad_from", "Bad from"), &mut x.bad, None);
            });
            about(ui, t("arch.d_limits_about", "If the second is lower than the first, less is worse. Without either, a number of mistakes is fine as long as it's none."));
        }
        // what was wrong isn't said of what's there by now
        if ui.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Text(_) | egui::Event::Paste(_) | egui::Event::Key { key: egui::Key::Backspace | egui::Key::Delete, pressed: true, .. }))) {
            x.problem = None;
        }
        super::delivery_hooks::trouble(ui, x.problem.as_deref());
        ui.add_space(8.0);
        let mut keep = true;
        ui.horizontal(|ui| {
            if first_button(ui, t("buttons.save", "Save"), vec2(90.0, 28.0)).clicked() {
                match self.save_tile(ui.ctx(), x) {
                    Ok(()) => keep = false,
                    Err(e) => x.problem = Some(e),
                }
            }
            if ui.button(t("buttons.cancel", "Cancel")).clicked() {
                keep = false;
            }
        });
        keep
    }

    fn secret_field(&mut self, ui: &mut Ui, x: &mut TileDialog) {
        let mut with = x.tile.clone();
        put_address(&mut with, &x.address);
        let has = match self.shared() {
            Some(_) => self.there().and_then(|b| b.dashboards.as_ref()).is_some_and(|d| d.secrets.contains(&format!("{}/{}", x.board, x.tile.id))),
            None => self.session().and_then(|s| secret_name(&s.project().id, &with)).is_some_and(|n| self.tile_secrets().0.contains_key(&n)),
        };
        let label = if has { t("arch.d_secret_again", "Token (only if it's another one)") } else { t("arch.d_secret", "Token, if it wants one") };
        ui.label(RichText::new(label).size(12.0));
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut x.secret).password(true).desired_width(if has { 300.0 } else { f32::INFINITY }).margin(egui::Margin::symmetric(8, 5))).widget_info(|| egui::WidgetInfo::labeled(egui::Role::PasswordInput, true, label));
            if has {
                ui.checkbox(&mut x.forget, t("arch.d_forget_secret", "Forget it"));
            }
        });
        let text = if self.shared().is_some() { t("arch.d_secret_server", "The server keeps it encrypted and never shows it again. It's only sent to this address.") } else { t("arch.d_secret_here", "It's kept on this computer, encrypted, and not in the file. It's only sent to this address.") };
        about(ui, text);
    }

    fn save_tile(&mut self, ctx: &Context, x: &TileDialog) -> Result<(), String> {
        let mut tile = x.tile.clone();
        put_address(&mut tile, &x.address);
        match &mut tile.source {
            AnySource::Known(Source::Note { text }) => *text = x.text.clone(),
            AnySource::Known(Source::Prometheus { query, hours, .. }) => (*query, *hours) = (x.query.clone(), (tile.show == Show::Line).then_some(x.hours as u32)),
            AnySource::Known(Source::Json { path, .. }) => *path = x.path.clone(),
            _ => {}
        }
        let number = |s: &str| -> Result<Option<f64>, String> {
            let s = s.trim().trim_end_matches('%').trim().replace(',', ".");
            if s.is_empty() { Ok(None) } else { s.parse::<f64>().ok().filter(|n| n.is_finite()).map(Some).ok_or_else(|| fill("arch.d_no_number", "“{text}” isn't a number", &[("text", &s)])) }
        };
        (tile.look, tile.bad) = if tile.show == Show::Status { (number(&x.look)?, number(&x.bad)?) } else { (None, None) };
        let Some(mut d) = self.dashboards().unwrap_or_default().into_iter().find(|d| d.id == x.board) else { return Err(t("arch.d_board_gone", "This dashboard isn't there any more").into()) };
        match d.tiles.iter().position(|t| t.id == tile.id) {
            Some(i) => d.tiles[i] = tile.clone(),
            None if x.new => dashboards::add(&mut d.tiles, tile.clone()),
            None => return Err(t("arch.d_tile_gone", "This tile isn't there any more").into()),
        }
        let d = dashboards::tidied(d)?;
        let secret = Some(x.secret.trim()).filter(|s| !s.is_empty());
        if self.shared().is_none() && tile.is_outside() && (secret.is_some() || x.forget) {
            let kept = d.tiles.iter().find(|t| t.id == tile.id).cloned().unwrap_or(tile.clone());
            let name = self.session().and_then(|s| secret_name(&s.project().id, &kept)).unwrap_or_default();
            if !self.keep_tile_secret(&name, secret) {
                return Err(t("arch.d_no_keyring", "There's no safe place for secrets on this computer, so it can't be kept").into());
            }
        }
        self.put_dashboard(if x.new { "Add a tile" } else { "Change a tile" }, d)?;
        if self.shared().is_some() && tile.is_outside() && (secret.is_some() || x.forget) {
            if let Some(m) = self.session().map(|s| s.number()).and_then(|n| self.architecture.dashboards.mine.get_mut(&n)) {
                m.tokens.retain(|t| t.0 != tile.id);
                m.tokens.push((tile.id.clone(), secret.map(Into::into)));
            }
            self.send_dashboards(ctx);
        }
        Ok(())
    }
}

fn put_address(t: &mut Tile, a: &str) {
    if let AnySource::Known(Source::Prometheus { address, .. } | Source::Json { address, .. }) = &mut t.source {
        *address = a.trim().into();
    }
}

/// What was done with a tile.
enum Deed {
    Edit,
    Delete,
    Nudge((i32, i32), bool),
    Drag(Vec2, bool),
    Drop,
    Show(Id),
    Page(Page),
    Open(String),
}

