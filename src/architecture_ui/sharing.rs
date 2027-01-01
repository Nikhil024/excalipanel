//! Landscapes on a server, as they're seen: signing in, choosing one, who else is there, what waits to be sent and what couldn't be
//! joined, and getting one's own there and back. How it travels is in `crate::shared`.

use super::dialogs::field;
use super::inspector::pick;
use super::objects::looker;
use super::{App, ArchitectureDialog};
use crate::app::Dialog;
use crate::architecture::mirror::Aside;
use crate::architecture::{Command, Id, Kind, Prepared, Project, Record, Session, Showing, Team, for_a_server, images_of, inventory, plain_name};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::model::{FileData, now_ms, new_id};
use crate::shared::line::{Line, Said, fetch, image};
use crate::shared::sign_in::Waiting;
use crate::shared::{Access, Account, Info, Listed, Organization, Shelf, Trouble, asking, tidy_address};
use crate::ui::{accent, bad, danger_item, first_button, icon_button, item, wrapped};
use egui::{Align2, Color32, Context, FontId, RichText, Sense, Ui, pos2, vec2};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::sync::mpsc::Receiver;
use std::time::Duration;
use web_time::Instant;

pub const CLOUD: &str = "M6 15.5 C2.5 15.5 2 11 5 10.2 C4.8 5.5 11.5 4.2 12.8 8.4 C17.5 7.8 18.5 15.5 14 15.5 Z";
const LOCKED: &str = "M5 9 L15 9 L15 17 L5 17 Z M7 9 L7 6.5 C7 2.5 13 2.5 13 6.5 L13 9";
/// Whoever said nothing for this long isn't there any more.
const IDLE: Duration = Duration::from_secs(25);

/// How it is with the connection.
#[derive(Clone, Debug, PartialEq)]
pub enum Link {
    Connecting,
    Online,
    Offline(String),
}

/// Somebody else who has the same landscape open.
#[derive(Clone, Debug, PartialEq)]
pub struct Person {
    pub user: Id,
    pub name: String,
    pub diagram: Option<Id>,
    pub shown: Option<Id>,
    pub point: Option<[f64; 2]>,
    seen: Instant,
}

/// A technology that an organization keeps, or the server for all.
#[derive(Clone, Debug, PartialEq, Default, serde::Deserialize)]
#[serde(default)]
pub struct Technology {
    pub id: Id,
    pub name: String,
    pub description: String,
    pub url: String,
    pub picture: bool,
    pub area: Option<crate::architecture::radar::Area>,
    /// What the organization decided about it.
    pub verdict: Option<crate::architecture::radar::Verdict>,
    /// Where that is.
    #[serde(skip)]
    pub(super) at: String,
}

/// A technology that waits for its picture, and what gets it then.
struct Bringing {
    technology: Technology,
    kind: Kind,
    ids: Vec<Id>,
    project: u64,
    answer: Option<Coming<Vec<u8>>>,
}

/// What an open landscape has besides its project if it's on a server.
pub struct Shared {
    pub account: Account,
    pub landscape: Id,
    /// The database of the server that this is a copy of.
    of: String,
    pub info: Info,
    line: Option<Line>,
    pub link: Link,
    /// The request that's on its way.
    flying: Option<Id>,
    /// When to try once more after there was no answer.
    again: Option<Instant>,
    pub talk: super::comments::Talk,
    /// Releases, reviews, and what's followed.
    pub beside: super::beside::Beside,
    /// What the organization has for all of its landscapes, to choose from.
    pub teams: Vec<Team>,
    pub technologies: Vec<Technology>,
    /// What's pinned for everybody. Nothing if the server doesn't know of that, so that everybody has their own.
    pub pins: Option<Vec<Id>>,
    /// How much everybody opened and changed things in a time, and who's in the teams.
    pub(super) everybody: super::everybody::Everybody,
    /// By the window that they're in.
    pub here: BTreeMap<Id, Person>,
    /// Images that are on both sides, or were asked for.
    images: BTreeSet<Id>,
    /// The state that was written down last, and when.
    kept: Option<u64>,
    kept_at: Instant,
    /// What others were told last, and when.
    told: Option<(Value, Instant)>,
}

impl Person {
    /// What's told of somebody, unless they're gone. Gives the window that they're in.
    pub(super) fn told(v: &Value) -> (Id, Option<Person>) {
        let text = |k: &str| v[k].as_str().map(Id::from);
        let point = serde_json::from_value(v["point"].clone()).ok();
        let p = Person { user: text("user").unwrap_or_default(), name: text("name").unwrap_or_default(), diagram: text("diagram"), shown: text("shown"), point, seen: Instant::now() };
        (text("at").unwrap_or_default(), (v["gone"] != true).then_some(p))
    }

    /// Whether they said something not long ago.
    pub(super) fn is_here(&self) -> bool {
        self.seen.elapsed() < IDLE
    }
}

impl Sharing {
    /// For tests: somebody else with their pointer at a place on the diagram.
    pub fn guest_for_tests(&mut self, name: &str, point: [f64; 2]) {
        self.guests.retain(|g| g.0 != name);
        self.guests.push((name.into(), Person { user: name.into(), name: name.into(), diagram: None, shown: None, point: Some(point), seen: Instant::now() }));
    }
}

impl Shared {
    /// It's known what came of a request. That may be told twice, by the time the next one is on its way.
    fn landed(&mut self, request: &str) {
        if self.flying.as_deref() == Some(request) {
            self.flying = None;
        }
    }

    pub(super) fn is_admin(&self) -> bool {
        self.info.role == "admin"
    }

    pub(super) fn line(&self) -> Option<&Line> {
        self.line.as_ref()
    }
}

/// An answer of a server that's waited for.
pub(super) type Coming<T> = Receiver<Result<T, Trouble>>;

/// Somebody signs in with their browser: what comes of it, how to give up, and where the browser goes.
type Signing = (Receiver<Result<Account, String>>, Arc<std::sync::atomic::AtomicBool>, String);

/// What goes on that has to do with servers, whatever landscape is in front.
#[derive(Default)]
pub struct Sharing {
    /// For tests: others at a diagram that isn't shared.
    guests: Vec<(Id, Person)>,
    pub(super) shelf: Option<Shelf>,
    signing: Option<Signing>,
    organizations: Option<Coming<Vec<Organization>>>,
    known: Vec<Organization>,
    listing: Option<Coming<Vec<Listed>>>,
    list: Vec<Listed>,
    /// What waits in which landscapes, as it was when the list came.
    unsent: Vec<(String, Id, String, usize)>,
    /// The teams of the organization that's looked at, for publishing.
    teams: Vec<Team>,
    asking_teams: Option<Coming<Vec<Team>>>,
    opening: Option<(Coming<Opened>, Account, Id)>,
    sending: Option<Coming<Listed>>,
    copying: Option<Receiver<Result<Project, String>>>,
    /// What a link led to, before anybody was signed in there, and whether that's a board.
    after_sign_in: Option<(String, Id, bool)>,
    bringing: Option<Bringing>,
    /// The landscape and the object in it that a link was about, until these are there.
    pub(crate) object_to_show: Option<(Id, Id)>,
    /// Why a page has nothing open any more.
    pub(crate) over: Option<String>,
    /// Whether whoever opened the page isn't signed in any more, or somebody else is.
    pub(crate) gone: bool,
    /// Somebody asked for a file of what's in front.
    pub(crate) wants_copy: bool,
}

struct Opened {
    project: Project,
    seq: u64,
    of: String,
    info: Info,
}

/// The window for all of it.
#[derive(Clone, Debug, Default)]
pub struct SharingDialog {
    pub server: String,
    /// The server that's looked at.
    pub at: Option<String>,
    pub organization: Option<Id>,
    pub search: String,
    pub problem: Option<String>,
    pub what: What,
    pub(super) fresh: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum What {
    #[default]
    Choose,
    SignIn,
    New(String),
    /// The project in front goes to the server. It keeps the id it's asked with, so that trying again doesn't make another one.
    Publish { name: String, with_past: bool, request: Id },
    /// Signing out would lose what wasn't sent yet, in so many landscapes.
    Leave(usize),
    /// What couldn't be joined.
    Aside,
    /// Links to the landscape in front.
    Links,
    /// Boards of the organization, instead of its landscapes.
    Boards,
}

/// A color that's somebody's own, the same on every computer.
fn color_of(user: &str) -> Color32 {
    const ALL: [Color32; 8] = [
        Color32::from_rgb(0xc9, 0x2a, 0x2a), Color32::from_rgb(0x18, 0x64, 0xab), Color32::from_rgb(0x2b, 0x8a, 0x3e), Color32::from_rgb(0x86, 0x2e, 0x9c),
        Color32::from_rgb(0xb3, 0x5c, 0x00), Color32::from_rgb(0x0b, 0x72, 0x85), Color32::from_rgb(0xa6, 0x1e, 0x4d), Color32::from_rgb(0x36, 0x4f, 0xc7),
    ];
    ALL[user.bytes().fold(7usize, |h, b| h.wrapping_mul(31).wrapping_add(b as usize)) % ALL.len()]
}

pub(super) fn avatar(ui: &mut Ui, user: &str, name: &str, size: f32) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(size, size), Sense::click());
    ui.painter().circle_filled(r.center(), size / 2.0 - 0.5, color_of(user));
    ui.painter().text(r.center(), Align2::CENTER_CENTER, initials(name), FontId::proportional(size * 0.48), Color32::WHITE);
    resp
}

fn initials(name: &str) -> String {
    let mut w = name.split_whitespace().filter_map(|w| w.chars().next());
    let first = w.next().unwrap_or('?');
    let last = w.next_back();
    std::iter::once(first).chain(last).flat_map(char::to_uppercase).collect()
}

fn shown_id(s: &Showing) -> Option<Id> {
    match s {
        Showing::Current => None,
        Showing::Version(i) | Showing::Draft(i) => Some(i.clone()),
        Showing::Base(i) => Some(format!("base-{i}")),
    }
}

impl Sharing {
    /// For a page, where somebody is signed in already.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn of(a: Account) -> Sharing {
        Sharing { shelf: Some(Shelf::of(a)), ..Default::default() }
    }
}

impl App {
    /// The landscape in front, if a server has it.
    pub fn shared(&self) -> Option<&Shared> {
        let key = self.arch.as_ref()?.project;
        self.projects.iter().find(|p| p.key == key)?.shared.as_deref()
    }

    /// Whether something may be done with the landscape in front. With a file of one's own everything may.
    pub fn may(&self, what: &str) -> bool {
        self.shared().is_none_or(|x| x.info.may(what))
    }

    /// How new lines go, as the organization of the landscape in front has it. In a file of one's own they're curved.
    pub(crate) fn new_line(&self) -> crate::architecture::Route {
        self.shared().and_then(|x| serde_json::from_value(x.info.settings["line"].clone()).ok()).unwrap_or_default()
    }

    /// Whether an organization lets AI be used on a landscape of its own, and that model. For files it's the user's choice alone.
    pub(crate) fn ai_may(&self, project: u64, model: Option<&str>) -> Result<(), String> {
        let Some(x) = self.projects.iter().find(|p| p.key == project).and_then(|p| p.shared.as_deref()) else { return Ok(()) };
        let s = &x.info.settings;
        // it's the server that says so, and without an answer it's a no
        if x.link != Link::Online {
            return Err(t("arch.ai_offline", "Without a connection it can't be asked whether AI may be used on this landscape").into());
        }
        if s["ai"] != true {
            return Err(t("arch.ai_not_there", "The organization of this landscape doesn't let AI be used on it").into());
        }
        let models: Vec<&str> = s["aiModels"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
        match model {
            Some(m) if !models.is_empty() && !models.iter().any(|x| x.trim().eq_ignore_ascii_case(m.trim())) => {
                Err(fill("arch.ai_other_model", "The organization of this landscape only lets these models be used on it: {models}", &[("models", &models.join(", "))]))
            }
            _ => Ok(()),
        }
    }

    pub(crate) fn tell_no_right(&mut self) {
        self.tell(t("arch.no_right", "You aren't allowed to do that in this landscape"));
    }

    pub(super) fn shared_mut(&mut self) -> Option<&mut Shared> {
        let key = self.arch.as_ref()?.project;
        self.projects.iter_mut().find(|p| p.key == key)?.shared.as_deref_mut()
    }

    pub(super) fn shelf(&mut self) -> &mut Shelf {
        let dir = self.data_folder();
        self.architecture.sharing.shelf.get_or_insert_with(|| Shelf::open(dir.as_deref()))
    }

    // ------------------------------------------------------------- what's going on

    /// Takes what servers tell, and sends what's to be sent. Called for each frame, whatever is in front.
    pub(crate) fn look_after_sharing(&mut self, ctx: &Context) {
        self.look_after_answers(ctx);
        self.look_after_technology(ctx);
        if std::mem::take(&mut self.architecture.sharing.wants_copy) {
            self.copy_shared(ctx);
        }
        self.look_after_boards(ctx);
        if self.projects.iter().all(|p| p.shared.is_none()) {
            return;
        }
        self.look_for_object();
        self.look_after_everybody(ctx);
        self.look_after_beside(ctx);
        let front = self.arch.as_ref().map(|v| v.project);
        let keys: Vec<u64> = self.projects.iter().filter(|p| p.shared.is_some()).map(|p| p.key).collect();
        for key in keys {
            // what others do waits while somebody holds something, and is joined with what comes of that
            if front == Some(key) {
                if self.canvas.busy() {
                    continue;
                }
                self.sync();
            }
            self.hear(ctx, key);
            self.tell_server(key);
        }
        self.tell_where(ctx);
        ctx.request_repaint_after(Duration::from_millis(1000));
    }

    fn hear(&mut self, ctx: &Context, key: u64) {
        let mut ended = None;
        let Some(p) = self.projects.iter_mut().find(|p| p.key == key) else { return };
        let Some(x) = p.shared.as_deref_mut() else { return };
        let mut notes = vec![];
        let was_aside = p.session.mirror().map_or(0, |m| m.aside.len());
        while let Some(said) = x.line.as_ref().and_then(Line::next) {
            match said {
                Said::Info(i) => {
                    let can = i.may("change");
                    if let Some(m) = p.session.mirror_mut() {
                        m.can_change = can;
                        m.teams = (i.role != "admin").then(|| i.teams.clone());
                    }
                    if !can {
                        x.flying = None;
                        p.session.refuse_all("You may only look at this landscape now.", now_ms());
                    }
                    x.info = *i;
                    x.kept = None;
                }
                Said::Online => {
                    x.link = Link::Online;
                    x.again = None;
                    self.architecture.sharing.gone = false;
                }
                Said::Offline(why) => {
                    x.link = Link::Offline(why);
                    x.here.clear();
                }
                Said::Change(d) => {
                    x.landed(&d.request);
                    if !d.drafts.is_empty() {
                        x.beside.want_again(super::beside::What::Proposals);
                    }
                    if p.session.take_delta(&d).is_err() {
                        // it can't be told how that came, so it begins anew from what the server has
                        x.line = None;
                        x.link = Link::Connecting;
                        ended = Some(Trouble::Away(String::new()));
                        break;
                    }
                }
                Said::Whole(q, seq, of) => {
                    x.flying = None;
                    x.beside.want_again(super::beside::What::Proposals);
                    x.of = of;
                    p.session.take_whole(*q, seq);
                }
                Said::Nothing(id) => {
                    x.landed(&id);
                    p.session.was_done(&id);
                }
                Said::Refused { request, why, both } => {
                    x.landed(&request);
                    p.session.was_refused(&request, &why, both, now_ms());
                }
                Said::Behind(id) => {
                    x.landed(&id);
                    // not at once, as it could be the same again
                    x.again = Some(Instant::now() + Duration::from_secs(3));
                    p.session.ask_anew();
                }
                Said::Unanswered(id) => {
                    x.landed(&id);
                    x.again = Some(Instant::now() + Duration::from_secs(3));
                }
                Said::NoImage(id) => {
                    x.images.remove(&id);
                }
                Said::Image(mut f) => {
                    // what isn't a picture says what it is by its name
                    if let Some(name) = p.session.project().attached_name(&f.id)
                        && let Some(b) = f.bytes()
                    {
                        *f = crate::model::FileData { id: f.id.clone(), ..crate::model::FileData::from_bytes(crate::architecture::documents::type_of(&name, &b), &b) };
                    }
                    let f = Arc::new(*f);
                    p.session.add_files(&[(f.id.clone(), f)].into_iter().collect());
                    x.kept = None;
                    self.arch.iter_mut().filter(|v| v.project == key).for_each(|v| v.forget());
                }
                Said::Other(name, v) if name == "presence" => {
                    match Person::told(&v) {
                        (at, None) => drop(x.here.remove(&at)),
                        (at, Some(p)) if x.line.as_ref().is_some_and(|l| l.at != at) => drop(x.here.insert(at, p)),
                        _ => {}
                    }
                }
                Said::Other(name, v) if name == "thread" => {
                    if v["gone"] == true {
                        x.talk.forget(v["id"].as_str().unwrap_or_default());
                    } else if let Ok(t) = serde_json::from_value(v) {
                        x.talk.take(t);
                    }
                }
                Said::Other(name, v) if name == "talk" => {
                    if let Ok(all) = serde_json::from_value(v["threads"].clone()) {
                        x.talk.take_all(all);
                    }
                    if let Ok(all) = serde_json::from_value(v["people"].clone()) {
                        x.talk.people = all;
                    }
                    x.pins = serde_json::from_value(v["pins"].clone()).ok();
                    x.teams = serde_json::from_value(v["teams"].clone()).unwrap_or_default();
                    // who's in them isn't the landscape's to know
                    x.teams.iter_mut().for_each(|t| t.extra.clear());
                    // those of the organization first
                    x.technologies = [("own", format!("/organizations/{}/technologies", x.info.organization)), ("common", "/technologies".into())].iter().flat_map(|(k, at)| {
                        let l: Vec<Technology> = serde_json::from_value(v["technologies"][k].clone()).unwrap_or_default();
                        l.into_iter().map(move |t| Technology { at: format!("{at}/{}/picture", t.id), ..t })
                    }).collect();
                }
                Said::Other(name, v) if matches!(name.as_str(), "release" | "proposals" | "memory" | "work" | "runs" | "dashboards") => drop(x.beside.hear(&name, &v)),
                Said::Other(name, v) if name == "pins" => x.pins = serde_json::from_value(v).ok(),
                Said::Other(name, v) if name == "inbox" => {
                    let all: Vec<super::comments::Notice> = serde_json::from_value(v).unwrap_or_default();
                    let new = all.iter().find(|n| !n.seen && x.talk.known && !x.talk.inbox.iter().any(|o| o.id == n.id));
                    if let Some(n) = new {
                        let what = match n.kind.as_str() {
                            _ if !n.what.is_empty() => super::following::told_line(n, true),
                            "mention" => fill("arch.told_mention", "{who} mentioned you in {within}", &[("who", &n.by), ("within", &n.within)]),
                            "reply" => fill("arch.told_reply", "{who} answered in {within}", &[("who", &n.by), ("within", &n.within)]),
                            _ => fill("arch.told_resolved", "{who} resolved a comment in {within}", &[("who", &n.by), ("within", &n.within)]),
                        };
                        notes.push(visual(&what));
                    }
                    x.talk.inbox = all;
                }
                Said::Other(..) => {}
                Said::NoAccess => {
                    ended = Some(Trouble::NotThere);
                    break;
                }
                Said::SignedOut => {
                    ended = Some(Trouble::SignedOut);
                    break;
                }
            }
        }
        // whatever was done here by somebody who may not
        if p.session.mirror().is_some_and(|m| !m.can_change && x.link == Link::Online && m.waiting() > 0) {
            p.session.refuse_all("You may only look at this landscape.", now_ms());
        }
        let aside = p.session.mirror().map_or(0, |m| m.aside.len());
        if aside > was_aside {
            notes.push(t("arch.put_aside_note", "Something you did couldn't be joined with what others did. Look at it in the panel at the side.").to_string());
        }
        if let Some(why) = p.session.last_problem.take() {
            notes.push(visual(&why));
        }
        x.here.retain(|_, h| h.is_here());
        // pictures that somebody else put there
        let missing: Vec<Id> = {
            let q = p.session.project();
            let models = std::iter::once(&q.model).chain(q.versions.iter().map(|v| &*v.model)).chain(q.drafts.iter().map(|d| &d.model));
            let all: BTreeSet<Id> = models.flat_map(images_of).collect();
            all.into_iter().filter(|i| !q.files.contains_key(i) && !x.images.contains(i)).collect()
        };
        if !missing.is_empty() && x.link == Link::Online
            && let Some(l) = &x.line
        {
            x.images.extend(missing.iter().cloned());
            l.get_images(missing);
        }
        let begin_again = matches!(&ended, Some(Trouble::Away(_)));
        if begin_again {
            let (a, l) = (x.account.clone(), x.landscape.clone());
            // with all of it, as what's here isn't what the server has
            x.line = Some(Line::open(ctx, a, &l, None, ""));
            x.flying = None;
            x.images = there(&p.session);
        } else if crate::IN_A_PAGE && ended == Some(Trouble::SignedOut) {
            // what's on the screen and what isn't sent yet stays, for when they're back
            (x.line, x.flying) = (None, None);
            x.link = Link::Offline(t("arch.not_signed_in", "You aren't signed in any more").into());
            x.here.clear();
            self.architecture.sharing.gone = true;
        } else if let Some(why) = ended {
            self.lose_shared(key, &why);
        }
        for n in notes {
            self.tell(n);
        }
    }

    /// Sends what's next, and keeps a copy on this computer now and then.
    fn tell_server(&mut self, key: u64) {
        let Some(p) = self.projects.iter_mut().find(|p| p.key == key) else { return };
        let Some(x) = p.shared.as_deref_mut() else { return };
        let ready = x.link == Link::Online && x.flying.is_none() && x.again.is_none_or(|t| Instant::now() >= t);
        if ready && p.session.mirror().is_some_and(|m| m.can_change && m.waiting() > 0)
            && let Some(l) = &x.line
        {
            // what it shows comes first
            let q = p.session.project();
            let used: BTreeSet<Id> = std::iter::once(&q.model).chain(q.drafts.iter().map(|d| &d.model)).flat_map(images_of).collect();
            let new: Vec<Id> = used.into_iter().filter(|i| !x.images.contains(i)).collect();
            for i in new {
                if let Some(f) = q.files.get(&i) {
                    l.put_image(f.clone());
                    x.images.insert(i);
                }
            }
            if let Some(r) = p.session.mirror_mut().and_then(|m| m.to_send()) {
                x.flying = Some(r.id.clone());
                x.again = None;
                l.request(r);
            }
        }
        let state = p.session.state();
        if x.kept != Some(state) && x.kept_at.elapsed() > Duration::from_millis(700) {
            x.kept = Some(state);
            x.kept_at = Instant::now();
            self.keep_shared_now(key);
        }
    }

    fn keep_shared_now(&self, key: u64) {
        if let Some(p) = self.projects.iter().find(|p| p.key == key) {
            self.keep_shared(p);
        }
    }

    /// Writes a shared landscape down, so that it's there without a connection, and nothing that waits is lost.
    pub(super) fn keep_shared(&self, p: &super::Open) {
        let (Some(x), Some(m), Some(shelf)) = (&p.shared, p.session.mirror(), &self.architecture.sharing.shelf) else { return };
        shelf.keep(&x.account, &x.landscape, &x.info, m.kept(), &p.session.project().files, &x.of);
    }

    pub(crate) fn keep_all_shared(&self) {
        self.projects.iter().for_each(|p| self.keep_shared(p));
        self.keep_boards();
        if let Some(s) = &self.architecture.sharing.shelf {
            s.finish();
        }
    }

    /// A shared landscape was closed. What wasn't sent yet waits for the next time.
    pub(super) fn close_shared(&mut self, p: &super::Open) {
        self.keep_shared(p);
        if let (Some(_), Some(m)) = (&p.shared, p.session.mirror())
            && m.waiting() > 0
        {
            let name = p.session.current().landscape.name.clone();
            self.tell(fill("arch.closed_unsent", "What you did in “{name}” and isn't sent yet ({n}) is kept here, and sent when you open it again", &[("name", &name), ("n", &m.waiting().to_string())]));
        }
    }

    /// It may not be looked at any more, so it isn't on the screen either.
    fn lose_shared(&mut self, key: u64, why: &Trouble) {
        let Some(p) = self.projects.iter().find(|p| p.key == key) else { return };
        let Some(x) = &p.shared else { return };
        let (name, waits) = (p.session.current().landscape.name.clone(), p.session.mirror().map_or(0, |m| m.waiting()));
        let (account, landscape) = (x.account.clone(), x.landscape.clone());
        let signed_out = *why == Trouble::SignedOut;
        // what somebody did and couldn't send waits for them to sign in again
        let stays = signed_out && waits > 0;
        if stays {
            self.keep_shared(p);
        }
        while let Some(i) = (0..self.tabs_len()).find(|i| self.tab_project(*i) == Some(key)) {
            self.show_tab(i);
            self.drop_tab(self.front_tab());
        }
        if !stays {
            self.shelf().forget(&account, &landscape);
        }
        if signed_out {
            self.architecture.sharing.known.clear();
        }
        let text = match (signed_out, waits) {
            (true, 0) => fill("arch.signed_out_of", "You aren't signed in at {server} any more, so “{name}” was closed", &[("server", &host(&account.server)), ("name", &name)]),
            (true, n) => fill("arch.signed_out_waits", "You aren't signed in at {server} any more. What you did in “{name}” and couldn't be sent ({n}) waits until you sign in again", &[("server", &host(&account.server)), ("name", &name), ("n", &n.to_string())]),
            (_, 0) => fill("arch.no_access_any_more", "“{name}” isn't there any more, or you can't look at it any more", &[("name", &name)]),
            (_, n) => fill("arch.no_access_lost", "You can't look at “{name}” any more. What you did there and couldn't be sent ({n}) is gone with it", &[("name", &name), ("n", &n.to_string())]),
        };
        if crate::IN_A_PAGE {
            self.architecture.sharing.over = Some(text);
            return;
        }
        self.tell(text);
    }

    /// Tells others who look at the same where one is.
    fn tell_where(&mut self, ctx: &Context) {
        let (diagram, showing) = (self.arch.as_ref().and_then(|v| v.diagram.clone()), self.session().map(|s| shown_id(s.showing())));
        let on_canvas = self.page().is_none() && !self.home.open;
        let pointer = ctx.input(|i| i.pointer.latest_pos()).filter(|p| on_canvas && self.canvas.rect.contains(*p));
        let point = pointer.map(|p| self.canvas.to_scene(p)).map(|[x, y]| [x.round(), y.round()]);
        let hidden = self.prefs.hide_presence;
        let key = self.arch.as_ref().map(|v| v.project);
        let Some(x) = self.projects.iter_mut().find(|p| Some(p.key) == key).and_then(|p| p.shared.as_deref_mut()) else { return };
        if x.link != Link::Online {
            return;
        }
        let now = if hidden { json!({ "gone": true }) } else { json!({ "diagram": diagram.filter(|_| on_canvas), "shown": showing.flatten(), "point": point }) };
        let late = |t: &Instant, s: f32| t.elapsed().as_secs_f32() > s;
        let due = match &x.told {
            None => !hidden,
            // not more often than anybody sees, and now and then that one is still there
            Some((v, at)) => *v != now && late(at, 0.12) || !hidden && late(at, 9.0),
        };
        if due {
            if let Some(l) = &x.line {
                l.place(now.clone());
            }
            x.told = Some((now, Instant::now()));
        } else if x.told.as_ref().is_some_and(|t| t.0 != now) {
            ctx.request_repaint_after(Duration::from_millis(130));
        }
    }

    // ------------------------------------------------------------------- answers

    fn look_after_answers(&mut self, ctx: &Context) {
        if let Some(r) = self.architecture.sharing.signing.as_ref().and_then(|s| s.0.try_recv().ok()) {
            self.architecture.sharing.signing = None;
            match r {
                Ok(a) => self.signed_in(ctx, a),
                Err(e) if e.is_empty() => {}
                Err(e) => self.sharing_problem(e),
            }
        }
        if let Some(r) = self.architecture.sharing.organizations.as_ref().and_then(|r| r.try_recv().ok()) {
            self.architecture.sharing.organizations = None;
            match r {
                Ok(l) => {
                    let first = l.first().map(|o| o.id.clone());
                    self.architecture.sharing.known = l;
                    let mut chosen = None;
                    if let Some(d) = self.sharing_open() {
                        if d.organization.is_none() {
                            d.organization = first;
                        }
                        chosen = d.organization.clone().zip(d.at.clone());
                    }
                    if let Some((o, at)) = chosen {
                        self.list_landscapes(ctx, &at, &o);
                    }
                }
                Err(e) => self.trouble_with_server(e),
            }
        }
        if let Some(r) = self.architecture.sharing.listing.as_ref().and_then(|r| r.try_recv().ok()) {
            self.architecture.sharing.listing = None;
            match r {
                Ok(l) => {
                    self.architecture.sharing.list = l;
                    // read once, as these can be large
                    self.architecture.sharing.unsent = self.shelf().unsent();
                }
                Err(e) => self.trouble_with_server(e),
            }
        }
        if let Some(r) = self.architecture.sharing.asking_teams.as_ref().and_then(|r| r.try_recv().ok()) {
            self.architecture.sharing.asking_teams = None;
            self.architecture.sharing.teams = r.unwrap_or_default();
        }
        if let Some(r) = self.architecture.sharing.opening.as_ref().and_then(|o| o.0.try_recv().ok()) {
            let (_, account, landscape) = self.architecture.sharing.opening.take().expect("just seen");
            match r {
                Ok(o) => {
                    self.dialog = None;
                    self.architecture.sharing.over = None;
                    self.show_shared(ctx, account, landscape, Session::mirrored(o.project, o.seq), o.info, o.of);
                }
                Err(e) => self.trouble_with_server(e),
            }
        }
        if let Some(r) = self.architecture.sharing.sending.as_ref().and_then(|r| r.try_recv().ok()) {
            self.architecture.sharing.sending = None;
            match r {
                Ok(l) => {
                    let at = self.sharing_open().and_then(|d| d.at.clone());
                    if let Some(at) = at {
                        self.open_shared(ctx, &at, &l.id);
                    }
                }
                Err(e) => self.trouble_with_server(e),
            }
        }
        if let Some(r) = self.architecture.sharing.copying.as_ref().and_then(|r| r.try_recv().ok()) {
            self.architecture.sharing.copying = None;
            match r {
                Ok(p) => {
                    self.show_copy(p);
                    if !crate::IN_A_PAGE {
                        self.tell(t("arch.copy_is_yours", "This is a copy of your own. Save it as a file. What you do in it goes nowhere else"));
                    }
                }
                Err(e) => self.tell(visual(&e)),
            }
        }
    }

    pub(super) fn sharing_open(&mut self) -> Option<&mut SharingDialog> {
        match &mut self.dialog {
            Some(Dialog::Architecture(ArchitectureDialog::Sharing(d))) => Some(d),
            _ => None,
        }
    }

    pub(super) fn sharing_problem(&mut self, e: String) {
        if crate::IN_A_PAGE && self.projects.is_empty() {
            self.architecture.sharing.over = Some(e);
            return;
        }
        match self.sharing_open() {
            Some(d) => d.problem = Some(e),
            None => self.tell(visual(&e)),
        }
    }

    pub(super) fn trouble_with_server(&mut self, e: Trouble) {
        if e == Trouble::SignedOut
            && let Some(at) = self.sharing_open().and_then(|d| d.at.clone())
        {
            // whatever is there of theirs is kept until they're back
            self.architecture.sharing.known.clear();
            if let Some(d) = self.sharing_open() {
                (d.what, d.server) = (What::SignIn, at);
            }
        }
        self.sharing_problem(e.to_string());
    }

    fn signed_in(&mut self, ctx: &Context, a: Account) {
        let server = a.server.clone();
        // what somebody else had open here isn't for whoever signed in now
        let others: Vec<u64> = self.projects.iter().filter(|p| p.shared.as_ref().is_some_and(|s| s.account.server == server && s.account.user != a.user)).map(|p| p.key).collect();
        for key in others {
            self.lose_shared(key, &Trouble::NotThere);
        }
        self.boards_signed_in(&a);
        for p in self.projects.iter_mut() {
            if let Some(x) = p.shared.as_deref_mut().filter(|x| x.account.server == server) {
                x.account = a.clone();
                x.line = None;
            }
        }
        let kept = self.shelf().add(a);
        self.reconnect(ctx);
        self.architecture.sharing.known.clear();
        if let Some(d) = self.sharing_open() {
            (d.at, d.organization, d.problem) = (Some(server.clone()), None, None);
            if d.what == What::SignIn {
                d.what = What::Choose;
            }
        }
        self.list_organizations(ctx, &server);
        if let Some((s, id, board)) = self.architecture.sharing.after_sign_in.take()
            && s == server
        {
            if board { self.open_board(ctx, &s, &id) } else { self.open_shared(ctx, &s, &id) }
        }
        if !kept && self.data_folder().is_some() {
            self.tell(t("arch.not_remembered", "There's no safe place on this computer to remember that, so you'll have to sign in again next time"));
        }
    }

    /// A copy that's somebody's own from here on. In a page that's a file at once, as nothing else can be open there.
    pub(super) fn show_copy(&mut self, p: Project) {
        if !crate::IN_A_PAGE {
            return self.show_project(Session::new(p));
        }
        let name = format!("{}.{}", p.model.landscape.name, super::ENDING);
        let _ = crate::app::write_file(name.replace(['/', '\\'], "-").as_ref(), Session::new(p).text().as_bytes());
        self.tell(fill("arch.given", "Saved {name}", &[("name", &name)]));
    }

    /// How many changes the server doesn't have yet.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn unsent(&mut self) -> usize {
        self.projects.iter().filter_map(|p| p.session.mirror()).map(|m| m.waiting()).sum::<usize>() + usize::from(self.has_loose_changes()) + self.boards_unsent()
    }

    /// Somebody looks at the page again. They may have signed in with another one meanwhile, or the network is back.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn back_again(&mut self, ctx: &Context) {
        self.connect_now();
        self.reconnect(ctx);
    }

    fn reconnect(&mut self, ctx: &Context) {
        self.reconnect_boards(ctx);
        for p in self.projects.iter_mut() {
            let seq = p.session.mirror().map_or(0, |m| m.seq);
            if let Some(x) = p.shared.as_deref_mut().filter(|x| x.line.is_none()) {
                x.line = Some(Line::open(ctx, x.account.clone(), &x.landscape, Some(seq), &x.of));
                (x.link, x.flying, x.images) = (Link::Connecting, None, there(&p.session));
            }
        }
    }

    // ------------------------------------------------------------------- what's done

    pub fn begin_sign_in(&mut self, ctx: &Context, server: &str, other: bool) {
        match tidy_address(server).map_err(String::from).and_then(|s| Waiting::begin(&s, other).map(|w| (s, w)).map_err(|e| e.to_string())) {
            Ok((s, mut w)) => {
                w.had = self.shelf().account(&s).filter(|_| !other).map(|a| a.token.clone());
                let (url, given_up) = (w.url.clone(), w.given_up.clone());
                self.architecture.sharing.signing = Some((crate::ai::aside(ctx, move || w.finish()), given_up, url.clone()));
                if let Some(d) = self.sharing_open() {
                    (d.server, d.problem) = (s, None);
                }
                if self.file_dialogs && crate::app::open_outside(&url).is_err() {
                    self.sharing_problem(t("arch.no_browser", "Your browser couldn't be opened. Copy the address and open it yourself").into());
                }
            }
            Err(e) => self.sharing_problem(e),
        }
    }

    /// Where the browser goes to sign in, while it's waited for.
    pub fn sign_in_address(&self) -> Option<&str> {
        self.architecture.sharing.signing.as_ref().map(|s| s.2.as_str())
    }

    /// Ends the session on the server, and leaves nothing of its landscapes here.
    pub fn sign_out(&mut self, ctx: &Context, server: &str) {
        let keys: Vec<u64> = self.projects.iter().filter(|p| p.shared.as_ref().is_some_and(|s| s.account.server == server)).map(|p| p.key).collect();
        // nothing of them is kept, so nothing is said of that either
        self.projects.iter_mut().filter(|p| keys.contains(&p.key)).for_each(|p| p.shared = None);
        for key in keys {
            while let Some(i) = (0..self.tabs_len()).find(|i| self.tab_project(*i) == Some(key)) {
                self.show_tab(i);
                self.drop_tab(self.front_tab());
            }
        }
        self.close_boards_of(server);
        if let Some(a) = self.shelf().account(server).cloned() {
            drop(asking(ctx, move || async move { a.ask("POST", "/sign-out", None).await }));
        }
        self.shelf().remove(server);
        (self.architecture.sharing.known, self.architecture.sharing.list) = (vec![], vec![]);
    }

    fn list_organizations(&mut self, ctx: &Context, server: &str) {
        let Some(a) = self.shelf().account(server).cloned() else { return };
        self.architecture.sharing.organizations = Some(asking(ctx, move || async move {
            let v = a.ask("GET", "/organizations", None).await?;
            serde_json::from_value(v).map_err(|e| Trouble::Away(e.to_string()))
        }));
    }

    /// The landscapes that were listed last: what they're called, and whether they can be changed.
    pub(super) fn sharing_list(&self) -> Vec<(Id, String, bool)> {
        self.architecture.sharing.list.iter().map(|l| (l.id.clone(), l.name.clone(), l.access == Access::Edit)).collect()
    }

    pub(super) fn lists_landscapes(&self) -> bool {
        self.architecture.sharing.listing.is_some()
    }

    pub(super) fn list_landscapes(&mut self, ctx: &Context, server: &str, organization: &str) {
        let Some(a) = self.shelf().account(server).cloned() else { return };
        self.architecture.sharing.list.clear();
        self.architecture.sharing.teams.clear();
        let (b, path) = (a.clone(), format!("/organizations/{organization}/teams"));
        self.architecture.sharing.asking_teams = Some(asking(ctx, move || async move {
            let v = b.ask("GET", &path, None).await?;
            let mut all: Vec<Team> = serde_json::from_value(v).map_err(|e| Trouble::Away(e.to_string()))?;
            all.iter_mut().for_each(|t| t.extra.clear());
            Ok(all)
        }));
        let path = format!("/organizations/{organization}/landscapes");
        self.architecture.sharing.listing = Some(asking(ctx, move || async move {
            let v = a.ask("GET", &path, None).await?;
            serde_json::from_value(v).map_err(|e| Trouble::Away(e.to_string()))
        }));
    }

    /// Opens what a link leads to. If nobody is signed in at that server, it asks first, with the server's address to look at.
    pub fn open_shared_link(&mut self, ctx: &Context, link: &str) {
        let Some(l) = crate::shared::link::read(link) else {
            return self.tell(t("arch.odd_link", "This link doesn't lead to a landscape"));
        };
        self.architecture.comments.wanted = l.thread.clone();
        self.architecture.sharing.object_to_show = l.object.clone().map(|o| (l.landscape.clone(), o));
        let known = self.shelf().account(&l.server).is_some();
        if let Some(b) = l.board.as_ref().filter(|_| known) {
            return self.open_board(ctx, &l.server, b);
        }
        if known {
            return self.open_shared(ctx, &l.server, &l.landscape);
        }
        self.ask_sharing(ctx, What::SignIn);
        self.architecture.sharing.after_sign_in = Some((l.server.clone(), l.board.clone().unwrap_or(l.landscape), l.board.is_some()));
        if let Some(d) = self.sharing_open() {
            d.server = l.server;
        }
    }

    /// Opens a landscape of a server. If there's a copy of it here, that's there at once, and brought up to date.
    pub fn open_shared(&mut self, ctx: &Context, server: &str, landscape: &str) {
        let open = self.projects.iter().find(|p| p.shared.as_ref().is_some_and(|s| s.account.server == server && s.landscape == landscape)).map(|p| p.key);
        if let Some(i) = open.and_then(|k| (0..self.tabs_len()).find(|i| self.tab_project(*i) == Some(k))) {
            self.dialog = None;
            return self.show_tab(i);
        }
        let Some(a) = self.shelf().account(server).cloned() else {
            return self.sharing_problem(t("arch.sign_in_first", "Sign in there first").into());
        };
        if let Some(s) = self.shelf().stored(&a, landscape) {
            let files: BTreeMap<Id, crate::model::FileData> = serde_json::from_value(s.files).unwrap_or_default();
            let files = files.into_iter().map(|(i, f)| (i, Arc::new(f))).collect();
            let info: Info = serde_json::from_value(s.info).unwrap_or_default();
            let mut session = Session::mirrored_again(s.kept);
            session.add_files(&files);
            self.dialog = None;
            return self.show_shared(ctx, a, landscape.into(), session, info, s.of);
        }
        let (b, l) = (a.clone(), landscape.to_string());
        let answer = asking(ctx, move || async move {
            let info: Info = serde_json::from_value(b.ask("GET", &format!("/landscapes/{l}"), None).await?).map_err(|e| Trouble::Away(e.to_string()))?;
            let (mut project, seq, of) = fetch(&b, &l).await?;
            let used: BTreeSet<Id> = images_of(&project.model).into_iter().collect();
            for id in used {
                if let Some(f) = image(&b, &l, &id).await? {
                    // what isn't a picture says what it is by its name
                    let typed = project.attached_name(&id).zip(f.bytes()).map(|(n, b)| crate::model::FileData { id: id.clone(), ..crate::model::FileData::from_bytes(crate::architecture::documents::type_of(&n, &b), &b) });
                    project.files.insert(id, Arc::new(typed.unwrap_or(f)));
                }
            }
            Ok(Opened { project, seq, of, info })
        });
        self.architecture.sharing.opening = Some((answer, a, landscape.into()));
    }

    fn show_shared(&mut self, ctx: &Context, account: Account, landscape: Id, mut session: Session, info: Info, of: String) {
        let seq = session.mirror().map_or(0, |m| m.seq);
        if let Some(m) = session.mirror_mut() {
            m.can_change = info.may("change");
            m.teams = (info.role != "admin").then(|| info.teams.clone());
        }
        (session.author, session.user) = (account.name.clone(), account.user.clone());
        let images = there(&session);
        self.show_project(session);
        let line = Line::open(ctx, account.clone(), &landscape, Some(seq), &of);
        let p = self.projects.last_mut().expect("just added");
        if let Some(r) = p.recovery.take() {
            r.end();
        }
        p.shared = Some(Box::new(Shared {
            account, landscape, of, info,
            line: Some(line),
            link: Link::Connecting,
            flying: None,
            again: None,
            talk: Default::default(),
            beside: Default::default(),
            teams: vec![],
            technologies: vec![],
            pins: None,
            everybody: Default::default(),
            here: BTreeMap::new(),
            images,
            kept: None,
            kept_at: Instant::now(),
            told: None,
        }));
        // that was before anybody knew that it's a shared one
        if let Some(d) = self.arch.as_ref().and_then(|v| v.diagram.clone()) {
            self.tell_opened(&d);
        }
    }

    /// Has a technology of the organization be put into the landscape, with its picture, and given to these.
    pub(super) fn bring_technology(&mut self, id: &str, kind: Kind, ids: &[Id]) {
        let Some(project) = self.arch.as_ref().map(|v| v.project) else { return };
        let Some(technology) = self.shared().and_then(|x| x.technologies.iter().find(|t| t.id == id).cloned()) else { return };
        self.architecture.sharing.bringing = Some(Bringing { technology, kind, ids: ids.to_vec(), project, answer: None });
    }

    fn look_after_technology(&mut self, ctx: &Context) {
        let front = self.arch.as_ref().map(|v| v.project);
        let Some(account) = self.shared().map(|x| x.account.clone()) else { return };
        let Some(b) = &mut self.architecture.sharing.bringing else { return };
        let picture = if b.technology.picture {
            let at = b.technology.at.clone();
            let r = b.answer.get_or_insert_with(|| asking(ctx, move || async move { account.send("GET", &at, None, 30).await }));
            match r.try_recv() {
                Err(std::sync::mpsc::TryRecvError::Empty) => return,
                r => r.ok().map(|r| r.map(|b| FileData::from_bytes("image/png", &b))),
            }
        } else {
            None
        };
        let Some(b) = self.architecture.sharing.bringing.take().filter(|b| Some(b.project) == front) else { return };
        let picture = match picture.transpose() {
            Ok(p) => p.map(Arc::new),
            Err(e) => return self.tell(visual(&e.to_string())),
        };
        self.settle();
        let t = b.technology;
        let icon = picture.as_ref().map(|p| p.id.clone()).unwrap_or_default();
        if let (Some(p), Some(s)) = (picture, self.session_mut()) {
            s.add_files(&[(p.id.clone(), p)].into_iter().collect());
        }
        let custom = !icon.is_empty();
        let record = crate::architecture::Technology { id: t.id.clone(), name: t.name.clone(), description: t.description, url: t.url, icon, custom, area: t.area, ..Default::default() };
        let Some(m) = self.session().map(|s| s.model()) else { return };
        let mut commands = vec![Command::Put { record: Record::Technology(Arc::new(record)) }];
        commands.extend(inventory::assign(m, b.kind, &b.ids, inventory::List::Technologies, &t.id, true));
        self.carry_out(&format!("Add {}", t.name), commands);
    }

    /// Where people who may see the landscape in front find it in a browser, if it's on a server.
    pub(super) fn address_of(&self) -> Option<String> {
        self.shared().map(|x| format!("{}/landscapes/{}", x.account.server, x.landscape))
    }

    /// Goes to the object that a link was about: where it's drawn, or in its table. It may only be there once the landscape is up to date.
    fn look_for_object(&mut self) {
        let here = self.shared().map(|x| x.landscape.clone());
        let Some((_, id)) = self.architecture.sharing.object_to_show.clone().filter(|o| Some(&o.0) == here.as_ref()) else { return };
        if self.session().is_some_and(|s| s.model().objects.contains_key(&id)) {
            self.architecture.sharing.object_to_show = None;
            if !self.show_where(Kind::Object, &id, None) {
                self.show_row(Kind::Object, &id);
            }
        } else if self.shared().is_some_and(|x| x.link == Link::Online) {
            self.architecture.sharing.object_to_show = None;
            self.tell(t("arch.object_gone", "What this link is about isn't there any more"));
        }
    }

    /// Something was opened, which the server counts for all.
    pub(super) fn tell_opened(&self, id: &str) {
        if let Some(l) = self.shared().and_then(|x| x.line.as_ref()) {
            l.view(id);
        }
    }

    /// Tries again at once, instead of after a while.
    pub fn connect_now(&mut self) {
        self.connect_boards_now();
        let key = self.arch.as_ref().map(|v| v.project);
        if let Some(x) = self.projects.iter_mut().find(|p| Some(p.key) == key).and_then(|p| p.shared.as_deref_mut()) {
            x.again = None;
            if let Some(l) = &x.line {
                l.hurry.store(true, Ordering::Relaxed);
            }
        }
    }

    /// A file of one's own with what the server has. The server is asked, as not everybody may.
    pub fn copy_shared(&mut self, ctx: &Context) {
        let Some(x) = self.shared() else { return };
        let (a, l) = (x.account.clone(), x.landscape.clone());
        self.architecture.sharing.copying = Some(asking(ctx, move || async move {
            let b = a.send("GET", &format!("/landscapes/{l}/file"), None, 120).await.map_err(|e| match e {
                Trouble::Away(e) => format!("There's no copy without a connection: {e}"),
                e => format!("There's no copy: {e}"),
            })?;
            Project::parse(&String::from_utf8_lossy(&b)).map_err(|e| e.to_string())
        }));
    }

    pub fn ask_sharing(&mut self, ctx: &Context, what: What) {
        self.settle();
        let last = self.shelf().accounts.last().map(|a| a.server.clone());
        let at = self.shared().map(|s| s.account.server.clone()).or(last);
        let what = if at.is_none() && what == What::Choose { What::SignIn } else { what };
        let server = at.clone().unwrap_or_default();
        self.dialog = Some(Dialog::Architecture(ArchitectureDialog::Sharing(SharingDialog { at: at.clone(), server, what, fresh: true, ..Default::default() })));
        if let Some(a) = at {
            self.architecture.sharing.known.clear();
            self.list_organizations(ctx, &a);
        }
    }

    pub fn ask_publish(&mut self, ctx: &Context) {
        let Some(name) = self.session().map(|s| s.current().landscape.name.clone()) else { return };
        self.ask_sharing(ctx, What::Publish { name, with_past: true, request: new_id() });
    }

    // ------------------------------------------------------------------- the window

    /// Returns whether it stays open.
    pub(super) fn sharing_dialog(&mut self, ui: &mut Ui, d: &mut SharingDialog) -> bool {
        let ctx = ui.ctx().clone();
        ui.set_width(560.0);
        if d.what == What::Aside {
            return self.aside_window(ui);
        }
        if let What::Leave(n) = d.what {
            return self.leave_window(ui, d, n);
        }
        if d.what == What::Links {
            return self.links_window(ui);
        }
        let publish = matches!(d.what, What::Publish { .. });
        ui.heading(if publish { t("arch.publish_title", "Publish to a server") } else if d.what == What::Boards { t("board.boards", "Boards") } else { t("arch.shared_landscapes", "Shared landscapes") });
        let accounts = self.shelf().accounts.clone();
        let account = d.at.as_ref().and_then(|a| accounts.iter().find(|x| x.server == *a)).cloned();
        let waiting = self.architecture.sharing.signing.is_some();
        if waiting || d.what == What::SignIn || account.is_none() {
            return self.sign_in_window(ui, d, waiting, !accounts.is_empty());
        }
        let account = account.expect("there's one");
        ui.horizontal(|ui| {
            let mut all: Vec<(Option<String>, String)> = accounts.iter().map(|a| (Some(a.server.clone()), host(&a.server))).collect();
            all.push((None, t("arch.another_server", "Another server…").into()));
            ui.scope(|ui| {
                ui.set_max_width(230.0);
                if let Some(s) = pick(ui, "server", t("arch.server", "Server"), &d.at, &all) {
                    match s {
                        Some(s) => {
                            (d.at, d.organization, d.problem) = (Some(s.clone()), None, None);
                            self.architecture.sharing.known.clear();
                            self.list_organizations(&ctx, &s);
                        }
                        None => (d.what, d.server) = (What::SignIn, String::new()),
                    }
                }
            });
            ui.label(RichText::new(visual(&fill("arch.as_who", "as {name}, {email}", &[("name", &account.name), ("email", &account.email)]))).size(12.5).weak());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let b = icon_button(ui, icons::MORE, t("arch.more", "More"), false, true, 26.0, "");
                egui::Popup::menu(&b).show(|ui| {
                    ui.set_width(210.0);
                    if item(ui, t("arch.manage_in_browser", "People and settings in the browser"), "") && self.file_dialogs {
                        let _ = crate::app::open_outside(&account.server);
                    }
                    if item(ui, t("arch.another_account", "Sign in as somebody else…"), "") {
                        self.begin_sign_in(&ctx, &account.server, true);
                    }
                    if danger_item(ui, t("arch.sign_out", "Sign out")) {
                        self.keep_all_shared();
                        match self.shelf().unsent().iter().filter(|u| u.0 == account.server).count() + self.shelf().unsent_boards().iter().filter(|u| u.0 == account.server).count() {
                            0 => {
                                (d.what, d.at) = (What::Choose, None);
                                self.sign_out(&ctx, &account.server);
                            }
                            n => d.what = What::Leave(n),
                        }
                    }
                });
            });
        });
        let known = self.architecture.sharing.known.clone();
        let organization = d.organization.as_ref().and_then(|o| known.iter().find(|x| x.id == *o)).cloned();
        if self.architecture.sharing.organizations.is_some() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(t("arch.asking", "Asking the server…"));
            });
        } else if known.is_empty() && d.problem.is_none() {
            wrapped(ui, t("arch.in_no_organization", "You aren't in an organization there yet. Have somebody invite you, or make one in the browser."), |t| t);
        } else if known.len() > 1 {
            let all: Vec<(Option<Id>, String)> = known.iter().map(|o| (Some(o.id.clone()), o.name.clone())).collect();
            if let Some(o) = pick(ui, "organization", t("arch.organization", "Organization"), &d.organization, &all) {
                if let Some(o) = &o {
                    self.list_landscapes(&ctx, &account.server, o);
                }
                d.organization = o;
            }
        }
        if let Some(p) = &d.problem {
            ui.colored_label(bad(ui), visual(p));
        }
        if let Some(o) = organization {
            let admin = o.role == "admin";
            if matches!(d.what, What::Choose | What::Boards) {
                self.landscapes_or_boards(ui, d, &account, &o);
            }
            match d.what.clone() {
                What::Boards => self.boards_window(ui, d, &account, &o),
                What::New(mut name) => {
                    let mut fresh = std::mem::take(&mut d.fresh);
                    field(ui, t("arch.name", "Name"), &mut name, Some(&mut fresh));
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        let busy = self.architecture.sharing.sending.is_some();
                        if ui.add_enabled_ui(!name.trim().is_empty() && !busy, |ui| first_button(ui, t("arch.create", "Create"), vec2(90.0, 28.0)).clicked()).inner {
                            self.send_landscape(&ctx, &account, &o.id, json!({ "request": new_id(), "name": name }));
                        }
                        if ui.button(t("arch.back", "Back")).clicked() {
                            name.clear();
                            d.what = What::Choose;
                        }
                    });
                    if let What::New(n) = &mut d.what {
                        *n = name;
                    }
                }
                What::Publish { .. } if !admin => {
                    wrapped(ui, t("arch.publish_admins", "Only admins of an organization can add landscapes to it."), |t| t);
                }
                What::Publish { .. } => return self.publish_window(ui, d, &account, &o),
                _ => self.choose_window(ui, d, &account, admin),
            }
        }
        ui.add_space(8.0);
        !ui.button(t("buttons.close", "Close")).clicked()
    }

    fn leave_window(&mut self, ui: &mut Ui, d: &mut SharingDialog, n: usize) -> bool {
        ui.heading(t("arch.leave_title", "Sign out and lose what isn't sent?"));
        wrapped(ui, &fill("arch.leave_about", "What you did in shared landscapes and on boards and couldn't be sent yet would be lost. How many of them: {n}. Connect first if you want to keep it.", &[("n", &n.to_string())]), |t| t);
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if ui.button(RichText::new(t("arch.leave_yes", "Sign out and lose it")).color(bad(ui))).clicked()
                && let Some(s) = d.at.take()
            {
                d.what = What::Choose;
                self.sign_out(&ui.ctx().clone(), &s);
            }
            if first_button(ui, t("arch.leave_no", "Stay signed in"), vec2(120.0, 28.0)).clicked() {
                d.what = What::Choose;
            }
        });
        true
    }

    fn sign_in_window(&mut self, ui: &mut Ui, d: &mut SharingDialog, waiting: bool, others: bool) -> bool {
        let ctx = ui.ctx().clone();
        let mut keep = true;
        if waiting {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(t("arch.go_on_in_browser", "Go on in your browser. This goes away once you're signed in there."));
            });
            ui.horizontal(|ui| {
                if ui.button(t("arch.copy_address", "Copy the address")).clicked()
                    && let Some(a) = self.sign_in_address()
                {
                    ui.ctx().copy_text(a.into());
                }
                if ui.button(t("buttons.cancel", "Cancel")).clicked()
                    && let Some(s) = self.architecture.sharing.signing.take()
                {
                    s.1.store(true, Ordering::Relaxed);
                }
            });
            return true;
        }
        wrapped(ui, t("arch.sharing_about", "A server is only needed to work on a landscape together. Your files stay where they are, and nothing is sent unless you publish it."), |t| t.weak());
        let mut fresh = std::mem::take(&mut d.fresh);
        let e = field(ui, t("arch.server_address", "Address of the server"), &mut d.server, Some(&mut fresh));
        if let Some(p) = &d.problem {
            ui.colored_label(bad(ui), visual(p));
        }
        ui.add_space(6.0);
        let enter = e.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        ui.horizontal(|ui| {
            let ready = !d.server.trim().is_empty();
            if ui.add_enabled_ui(ready, |ui| first_button(ui, t("arch.sign_in", "Sign in"), vec2(90.0, 28.0)).clicked()).inner || ready && enter {
                let server = d.server.clone();
                d.problem = None;
                match tidy_address(&server) {
                    Ok(s) => {
                        d.server = s.clone();
                        self.begin_sign_in(&ctx, &s, false);
                    }
                    Err(e) => d.problem = Some(e.into()),
                }
            }
            if others && ui.button(t("arch.back", "Back")).clicked() {
                d.what = What::Choose;
                d.at = self.shelf().accounts.last().map(|a| a.server.clone());
            }
            keep &= !ui.button(t("buttons.cancel", "Cancel")).clicked();
        });
        keep
    }

    fn choose_window(&mut self, ui: &mut Ui, d: &mut SharingDialog, account: &Account, admin: bool) {
        let ctx = ui.ctx().clone();
        ui.horizontal(|ui| {
            looker(ui, &mut d.search, t("arch.search_landscapes", "Search landscapes..."));
            if admin {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add(egui::Button::new(t("arch.new_landscape", "New landscape…")).min_size(vec2(0.0, 28.0))).clicked() {
                        (d.what, d.fresh) = (What::New(String::new()), true);
                    }
                });
            }
        });
        let busy = self.architecture.sharing.opening.is_some();
        if busy || self.architecture.sharing.listing.is_some() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(if busy { t("arch.opening", "Opening…") } else { t("arch.asking", "Asking the server…") });
            });
        }
        let wanted = plain_name(&d.search);
        let list = self.architecture.sharing.list.clone();
        if list.is_empty() && self.architecture.sharing.listing.is_none() && d.problem.is_none() {
            ui.label(RichText::new(t("arch.no_landscapes", "There are no landscapes here that you can look at")).weak());
        }
        let unsent = self.architecture.sharing.unsent.clone();
        let mut open = None;
        egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
            for l in list.iter().filter(|l| plain_name(&l.name).contains(&wanted)) {
                let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::click());
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, !busy, &l.name));
                let v = ui.visuals();
                if resp.hovered() || resp.has_focus() {
                    ui.painter().rect_filled(r, 6.0, v.widgets.inactive.bg_fill);
                }
                icons::paint(ui.painter(), super::objects::square(r.left() + 16.0, r, 18.0), CLOUD, accent(v.dark_mode), 1.4);
                let line = |a: f32, b: f32| egui::Rect::from_min_max(pos2(r.left() + 34.0, r.top() + a), pos2(r.right() - 8.0, r.top() + b));
                super::table::cell(ui.painter(), line(2.0, 21.0), &visual(&l.name), v.text_color(), 14.0);
                let mut about = fill("arch.changed_when", "Changed {when}", &[("when", &super::overview::ago(l.changed))]);
                if l.access == Access::View {
                    about = format!("{about} · {}", t("arch.only_to_look", "only to look at"));
                }
                if let Some(u) = unsent.iter().find(|u| u.0 == account.server && u.1 == l.id) {
                    about = format!("{about} · {}", fill("arch.n_not_sent", "unsent changes: {n}", &[("n", &u.3.to_string())]));
                }
                super::table::cell(ui.painter(), line(20.0, 38.0), &visual(&about), v.weak_text_color(), 12.0);
                if resp.clicked() && !busy {
                    open = Some(l.id.clone());
                }
            }
        });
        if let Some(l) = open {
            d.problem = None;
            self.open_shared(&ctx, &account.server, &l);
        }
    }

    fn send_landscape(&mut self, ctx: &Context, a: &Account, organization: &str, body: Value) {
        let (a, path) = (a.clone(), format!("/organizations/{organization}/landscapes"));
        self.architecture.sharing.sending = Some(asking(ctx, move || async move {
            let b = a.send("POST", &path, Some(("application/json", body.to_string().as_bytes())), 300).await?;
            serde_json::from_slice(&b).map_err(|e| Trouble::Away(e.to_string()))
        }));
    }

    fn publish_window(&mut self, ui: &mut Ui, d: &mut SharingDialog, account: &Account, o: &Organization) -> bool {
        let ctx = ui.ctx().clone();
        let What::Publish { mut name, mut with_past, request } = d.what.clone() else { return true };
        let Some(p) = self.session().map(|s| s.project().clone()) else { return false };
        let mut fresh = std::mem::take(&mut d.fresh);
        field(ui, t("arch.name", "Name"), &mut name, Some(&mut fresh));
        if !p.memories.is_empty() {
            ui.checkbox(&mut with_past, t("arch.publish_past_memories", "With its versions, the proposals that are open, its releases and what's remembered"));
        } else if !p.releases.is_empty() {
            ui.checkbox(&mut with_past, t("arch.publish_past_releases", "With its versions, the proposals that are open, and its releases"));
        } else if !p.versions.is_empty() || !p.drafts.is_empty() {
            ui.checkbox(&mut with_past, t("arch.publish_past", "With its versions and the proposals that are open"));
        }
        let (mut ready, told) = match for_a_server(&p, &self.architecture.sharing.teams, with_past) {
            Ok(r) => r,
            Err(e) => {
                ui.colored_label(bad(ui), visual(&e.message));
                return !ui.button(t("buttons.close", "Close")).clicked();
            }
        };
        let m = &p.model;
        let n = |n: usize| n.to_string();
        let what = fill("arch.publish_what", "{objects} objects, {connections} connections, {diagrams} diagrams, {flows} flows", &[
            ("objects", &n(m.objects.values().filter(|o| o.kind != crate::architecture::ObjectKind::Root).count())), ("connections", &n(m.connections.len())), ("diagrams", &n(m.diagrams.len())), ("flows", &n(m.flows.len())),
        ]);
        ui.add_space(4.0);
        ui.label(RichText::new(visual(&fill("arch.publish_where", "Goes to {organization} on {server}:", &[("organization", &o.name), ("server", &host(&account.server))]))).strong());
        ui.label(what);
        for l in prepared_lines(&told) {
            ui.label(RichText::new(format!("·  {l}")).size(12.5));
        }
        if self.architecture.sharing.list.iter().any(|l| plain_name(&l.name) == plain_name(&name)) {
            ui.label(RichText::new(visual(&fill("arch.publish_twice", "There's already a landscape called “{name}”. This becomes another one next to it, and changes nothing in that.", &[("name", &name)]))).size(12.5).color(bad(ui)));
        }
        ui.label(RichText::new(t("arch.publish_about", "This file stays as it is, and goes on by itself. Everybody in the organization can look at the landscape, unless admins say otherwise.")).size(12.5).weak());
        ui.add_space(6.0);
        let mut keep = true;
        let busy = self.architecture.sharing.sending.is_some();
        // which teams are there already has to be known first
        let ready_to = !busy && self.architecture.sharing.asking_teams.is_none();
        ui.horizontal(|ui| {
            if ui.add_enabled_ui(!name.trim().is_empty() && ready_to, |ui| first_button(ui, t("arch.publish", "Publish"), vec2(90.0, 28.0)).clicked()).inner {
                Arc::make_mut(&mut ready.model.landscape).name = name.split_whitespace().collect::<Vec<_>>().join(" ");
                let v: Value = serde_json::from_str(&ready.to_file()).expect("it was just written");
                d.problem = None;
                self.send_landscape(&ctx, account, &o.id, json!({ "request": request, "project": v }));
            }
            keep &= !ui.add_enabled(!busy, egui::Button::new(t("buttons.cancel", "Cancel"))).clicked();
            if busy {
                ui.spinner();
                ui.label(t("arch.sending", "Sending…"));
            }
        });
        d.what = What::Publish { name, with_past, request };
        keep
    }

    /// What couldn't be joined with what others did.
    fn aside_window(&mut self, ui: &mut Ui) -> bool {
        ui.heading(t("arch.put_aside_title", "What couldn't be joined"));
        wrapped(ui, t("arch.put_aside_about", "Others changed the same, or it isn't allowed any more. The landscape is as the others left it. You can keep yours as a file, and do again what's still right."), |t| t.weak());
        let all: Vec<Aside> = self.session().and_then(|s| s.mirror()).map(|m| m.aside.clone()).unwrap_or_default();
        let (mut gone, mut keep_as) = (None, None);
        let may_keep = self.may("export");
        egui::ScrollArea::vertical().max_height(360.0).show(ui, |ui| {
            for (i, a) in all.iter().enumerate().rev() {
                ui.add_space(6.0);
                ui.label(RichText::new(visual(&a.label)).strong());
                ui.label(RichText::new(format!("{}  ·  {}", visual(&a.why), super::history::when(a.time))).size(12.5));
                for o in a.both.iter().take(6) {
                    let field = super::history::field_word(&o.field);
                    let now = o.latest.as_ref().map(|v| fill("arch.is_now", "is now {value}", &[("value", &super::history::value_text(&Some(v.clone())))])).unwrap_or_default();
                    ui.label(RichText::new(visual(format!("{}  {field}  {now}", o.name).trim())).size(12.0).weak());
                }
                ui.horizontal(|ui| {
                    if may_keep && ui.small_button(if crate::IN_A_PAGE { t("arch.save_mine", "Save mine as a file") } else { t("arch.keep_mine", "Open mine as a file of its own") }).clicked() {
                        keep_as = Some(a.clone());
                    }
                    if ui.small_button(t("arch.let_go", "Let go of it")).clicked() {
                        gone = Some(i);
                    }
                });
            }
        });
        if let Some(i) = gone
            && let Some(m) = self.session_mut().and_then(|s| s.mirror_mut())
            && i < m.aside.len()
        {
            m.aside.remove(i);
            let key = self.arch.as_ref().map(|v| v.project);
            if let Some(x) = self.projects.iter_mut().find(|p| Some(p.key) == key).and_then(|p| p.shared.as_deref_mut()) {
                x.kept = None;
            }
            return all.len() > 1;
        }
        if let Some(a) = keep_as {
            let files = self.session().map(|s| s.project().files.clone()).unwrap_or_default();
            let empty = Project::empty("x", "x");
            let mut mine = Project { id: new_id(), model: a.mine.clone(), files, ..empty };
            let name = fill("arch.my_name", "{name}, mine", &[("name", &mine.model.landscape.name)]);
            Arc::make_mut(&mut mine.model.landscape).name = name;
            self.show_copy(mine);
            return false;
        }
        ui.add_space(8.0);
        !ui.button(t("buttons.close", "Close")).clicked()
    }

    // ------------------------------------------------------------------- on the screen

    /// The line below the name of a landscape: how it is with the server, and who's there.
    pub(super) fn shared_line(&mut self, ui: &mut Ui) {
        let Some(x) = self.shared() else { return };
        let (waiting, aside) = self.session().and_then(|s| s.mirror()).map_or((0, 0), |m| (m.waiting(), m.aside.len()));
        let (text, more, fine) = match &x.link {
            Link::Online if waiting > 0 => (t("arch.sending", "Sending…").to_string(), String::new(), true),
            Link::Online if !x.info.may("change") => (t("arch.shared_look", "Shared, only to look at").into(), String::new(), true),
            Link::Online => (t("arch.shared_online", "Shared, all is sent").into(), String::new(), true),
            Link::Connecting => (t("arch.connecting", "Connecting…").into(), String::new(), true),
            Link::Offline(why) => (
                if waiting > 0 { fill("arch.offline_waits", "Not connected, unsent: {n}", &[("n", &waiting.to_string())]) } else { t("arch.offline", "Not connected").into() },
                why.clone(),
                false,
            ),
        };
        let about = fill("arch.shared_about", "{server}, as {name}", &[("server", &host(&x.account.server)), ("name", &x.account.name)]);
        let mut people: Vec<Person> = x.here.values().cloned().collect();
        people.sort_by(|a, b| (&a.name, &a.user).cmp(&(&b.name, &b.user)));
        people.dedup_by(|a, b| a.user == b.user);
        let (mut again, mut show_aside, mut follow) = (false, false, None);
        let ink = if fine { accent(ui.visuals().dark_mode) } else { bad(ui) };
        ui.allocate_ui_with_layout(vec2(ui.available_width(), 22.0), egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            if !fine {
                again = ui.small_button(t("arch.try_now", "Try now")).clicked();
            }
            if people.len() > 4 {
                ui.label(RichText::new(format!("+{}", people.len() - 4)).size(12.0));
            }
            for p in people.iter().take(4).rev() {
                let resp = avatar(ui, &p.user, &p.name, 22.0);
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, fill("arch.who_is_here", "{name} is here", &[("name", &p.name)])));
                if resp.on_hover_text(visual(&fill("arch.go_where", "Go to where {name} is", &[("name", &p.name)]))).clicked() {
                    follow = Some(p.clone());
                }
            }
            // what's left is for the words
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                let (r, _) = ui.allocate_exact_size(vec2(18.0, 22.0), Sense::hover());
                icons::paint(ui.painter(), egui::Rect::from_center_size(r.center(), vec2(16.0, 16.0)), CLOUD, ink, 1.4);
                let l = ui.add(egui::Label::new(RichText::new(visual(&text)).size(12.5)).truncate());
                l.on_hover_text(if more.is_empty() { visual(&about) } else { visual(&format!("{about}\n{more}")) });
            });
        });
        if aside > 0 {
            let text = if aside == 1 { t("arch.one_put_aside", "1 change couldn't be joined").to_string() } else { fill("arch.n_put_aside", "{n} changes couldn't be joined", &[("n", &aside.to_string())]) };
            show_aside = ui.add(egui::Button::new(RichText::new(text).size(12.5).color(bad(ui))).min_size(vec2(ui.available_width(), 24.0))).clicked();
        }
        let unseen = self.talk().map_or(0, |t| t.unseen());
        if unseen > 0 && ui.add(egui::Button::new(RichText::new(fill("arch.for_you", "New for you: {n}", &[("n", &unseen.to_string())])).size(12.5)).min_size(vec2(ui.available_width(), 24.0))).clicked() {
            self.architecture.comments.tab = super::comments::Tab::Inbox;
            self.turn_to(super::Page::Comments);
        }
        if again {
            self.connect_now();
        }
        if show_aside {
            self.settle();
            self.dialog = Some(Dialog::Architecture(ArchitectureDialog::Sharing(SharingDialog { what: What::Aside, ..Default::default() })));
        }
        if let Some(p) = follow {
            self.go_where(&p);
        }
    }

    fn go_where(&mut self, p: &Person) {
        let Some(s) = self.session() else { return };
        let q = s.project();
        let to = match &p.shown {
            None => Showing::Current,
            Some(i) if q.versions.iter().any(|v| v.id == *i) => Showing::Version(i.clone()),
            Some(i) if q.drafts.iter().any(|d| d.id == *i) => Showing::Draft(i.clone()),
            _ => return,
        };
        self.show_state(to);
        if let Some(d) = &p.diagram {
            self.show_diagram(d);
            self.turn_to(super::Page::Diagram);
            if let Some([x, y]) = p.point {
                let b = crate::geom::Bounds::from_corners([x - 5.0, y - 5.0], [x + 5.0, y + 5.0]);
                if !self.canvas.shows(&b) {
                    self.canvas.center_at([x, y]);
                }
            }
        }
    }

    /// The cursors of others on the diagram in front.
    pub(super) fn show_cursors(&mut self, ui: &Ui) {
        let Some(x) = self.shared() else {
            // tests have nobody at a server
            let some = std::mem::take(&mut self.architecture.sharing.guests);
            if !some.is_empty() {
                self.paint_cursors(ui, &some);
            }
            self.architecture.sharing.guests = some;
            return;
        };
        let (on, shown) = (self.arch.as_ref().and_then(|v| v.diagram.as_ref()), self.session().and_then(|s| shown_id(s.showing())));
        let there: Vec<(Id, Person)> = x.here.iter().filter(|p| p.1.diagram.as_ref() == on && p.1.shown == shown).map(|p| (p.0.clone(), p.1.clone())).collect();
        self.paint_cursors(ui, &there);
    }

    /// Cursors with the names of whose they are.
    pub(super) fn paint_cursors(&mut self, ui: &Ui, there: &[(Id, Person)]) {
        let mut some = false;
        for (window, p) in there {
            let Some(at) = p.point.map(|at| self.gliding_cursor(window, at)).map(|at| self.canvas.to_screen(at)) else { continue };
            if !self.canvas.rect.contains(at) {
                continue;
            }
            some = true;
            let c = color_of(&p.user);
            let w = |x: f32, y: f32| at + vec2(x, y);
            let shape = vec![at, w(0.0, 17.0), w(4.6, 13.0), w(11.5, 12.4)];
            ui.painter().add(egui::Shape::convex_polygon(shape, c, egui::Stroke::new(1.5, Color32::WHITE)));
            let name: String = p.name.chars().take(24).collect();
            let g = ui.painter().layout_no_wrap(visual(&name), FontId::proportional(12.0), Color32::WHITE);
            let r = egui::Rect::from_min_size(w(11.0, 15.0), g.size() + vec2(10.0, 4.0));
            ui.painter().rect_filled(r, 5.0, c);
            ui.painter().galley(r.min + vec2(5.0, 2.0), g, Color32::WHITE);
        }
        if some && self.cursors_glide() && super::motion::is_seen(ui.ctx()) {
            ui.ctx().request_repaint();
        } else if some {
            ui.ctx().request_repaint_after(Duration::from_secs(1));
        }
    }

    /// The entries of a menu that have to do with servers.
    pub(super) fn sharing_entries(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        if self.shared().is_some() {
            if self.may("share") && item(ui, t("arch.links_more", "Links for others…"), "") {
                self.ask_links(&ctx);
            }
            if self.may_invite() && item(ui, t("arch.invite_more", "Invite somebody…"), "") {
                self.ask_invite();
            }
            let may = self.shared().is_some_and(|x| x.info.may("export"));
            if may && item(ui, t("arch.copy_as_file", "Make a copy as a file…"), "") {
                self.copy_shared(&ctx);
            }
            let mut seen = !self.prefs.hide_presence;
            if ui.checkbox(&mut seen, t("arch.show_me", "Others see where I am")).changed() {
                self.prefs.hide_presence = !seen;
                self.save_preferences();
            }
        } else if item(ui, t("arch.publish_more", "Publish to a server…"), "") {
            self.ask_publish(&ctx);
        }
        #[cfg(target_arch = "wasm32")]
        if crate::IN_A_PAGE {
            if item(ui, t("arch.to_all_landscapes", "To your landscapes"), "") {
                crate::web::go("/");
            }
            return;
        }
        if item(ui, t("arch.shared_landscapes_more", "Shared landscapes…"), "") {
            self.ask_sharing(&ctx, What::Choose);
        }
    }

    /// Says that an object is its owners' only, or lets them have it so. Gives whether it can be changed.
    pub(super) fn lock_part(&mut self, ui: &mut Ui, id: &str) -> bool {
        let Some(o) = self.session().and_then(|s| s.model().objects.get(id).cloned()) else { return true };
        let shut = self.session().is_some_and(|s| s.is_locked_here(id));
        if shut {
            let names = self.session().map(|s| o.teams.iter().filter_map(|t| s.model().teams.get(t)).map(|t| t.name.clone()).collect::<Vec<_>>().join(", ")).unwrap_or_default();
            egui::Frame::new().fill(ui.visuals().widgets.inactive.bg_fill).corner_radius(6).inner_margin(egui::Margin::symmetric(8, 6)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
                    icons::paint(ui.painter(), r, LOCKED, ui.visuals().text_color(), 1.4);
                    ui.add(egui::Label::new(RichText::new(visual(&fill("arch.locked_by", "Locked by its owners: {teams}", &[("teams", &names)]))).size(12.5)).wrap());
                });
            });
        }
        !shut
    }

    /// Whether an object is for its owners only, for those who may say so.
    pub(super) fn lock_choice(&mut self, ui: &mut Ui, id: &str) {
        let Some(x) = self.shared() else { return };
        let (admin, teams) = (x.is_admin(), x.info.teams.clone());
        let Some(o) = self.session().and_then(|s| s.model().objects.get(id).cloned()) else { return };
        if o.teams.is_empty() || self.view || !(admin || o.teams.iter().any(|t| teams.contains(t))) {
            return;
        }
        let mut locked = o.locked;
        if ui.checkbox(&mut locked, t("arch.only_owners", "Only its owners change it")).on_hover_text(t("arch.only_owners_about", "Also what goes out of it, and its diagrams. What's inside of it isn't locked by that")).changed() {
            self.settle();
            let label = fill(if locked { "arch.lock_label" } else { "arch.unlock_label" }, if locked { "Lock {name}" } else { "Unlock {name}" }, &[("name", &o.name)]);
            self.patch(&label, crate::architecture::Kind::Object, id, json!({ "locked": locked }));
        }
    }
}

/// Asks a server whether AI may be used on a landscape, and with that model. No answer is a no.
pub(super) async fn ask_whether_ai_may(a: &Account, landscape: &str, model: &str) -> Result<(), String> {
    let model: String = model.bytes().map(|b| if b.is_ascii_alphanumeric() { char::from(b).to_string() } else { format!("%{b:02X}") }).collect();
    let path = format!("/landscapes/{landscape}/ai?model={model}");
    let v = a.ask("GET", &path, None).await.map_err(|e| e.to_string())?;
    if v["allowed"] == true { Ok(()) } else { Err(v["why"].as_str().unwrap_or("The organization doesn't allow AI on this landscape.").into()) }
}

/// The images that the server and this computer have.
fn there(s: &Session) -> BTreeSet<Id> {
    let Some(base) = s.mirror().map(|m| m.base()) else { return BTreeSet::new() };
    let models = std::iter::once(&base.model).chain(base.versions.iter().map(|v| &*v.model)).chain(base.drafts.iter().map(|d| &d.model));
    models.flat_map(images_of).filter(|i| s.project().files.contains_key(i)).collect()
}

pub(super) fn host(server: &str) -> String {
    server.split_once("://").map_or(server, |s| s.1).to_string()
}

fn prepared_lines(p: &Prepared) -> Vec<String> {
    let n = |key, text: &'static str, n: usize| fill(key, text, &[("n", &n.to_string())]);
    let mut out = vec![];
    if p.versions + p.drafts > 0 {
        out.push(fill("arch.publish_n_past", "Versions: {versions}, open proposals: {drafts}", &[("versions", &p.versions.to_string()), ("drafts", &p.drafts.to_string())]));
    }
    if p.releases > 0 {
        out.push(n("arch.publish_releases", "Releases: {n}, without who told of them", p.releases));
    }
    if p.memories > 0 {
        out.push(n("arch.publish_memories", "Memories: {n}, without who wrote them", p.memories));
    }
    if p.teams > 0 {
        out.push(n("arch.publish_teams", "Teams that are there already, and own the same: {n}", p.teams));
    }
    if p.cleaned > 0 {
        out.push(n("arch.publish_cleaned", "Texts that paths on your computer, mail addresses or keys are taken out of: {n}", p.cleaned));
    }
    if p.unlocked > 0 {
        out.push(n("arch.publish_unlocked", "Locks taken off, as nobody there could open them: {n}", p.unlocked));
    }
    out.push(t("arch.publish_no_history", "Its history stays here, with who did what").into());
    out
}
