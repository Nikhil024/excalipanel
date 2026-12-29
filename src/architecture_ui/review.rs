//! Shows what somebody proposes for a model, each with what shows it, for the user to decide on. What was read on a
//! picture is shown next to it.

use super::assist::Waiting;
use super::inspector::{Picked, parent_name, search_pick};
use super::{App, ArchitectureDialog, kind_icon, kind_word};
use crate::ai;
use crate::app::Dialog;
use crate::architecture::proposal::{By, Choice, Item, Proposal, Seen, What, Why};
use crate::architecture::{Id, Kind, Model, ObjectKind, Session, Showing, would};
use crate::icons;
use crate::lang::{fill, fill_plain, t, visual};
use crate::model::{new_id, now_ms};
use crate::raster;
use crate::ui::{bad, accent, first_button, wrapped};
use base64::Engine;
use egui::{Color32, FontId, Rect, RichText, ScrollArea, Sense, Stroke, StrokeKind, Ui, Vec2, pos2, vec2};
use serde_json::{Value, json};
use std::path::Path;

const LIST: f32 = 620.0;
const PICTURE: f32 = 430.0;
/// How many proposals wait at the same time.
const MOST: usize = 20;
/// The side of a picture as it's sent. Services make larger ones smaller themselves.
const LONGEST: u32 = 1568;
const MOST_BYTES: u64 = 20 << 20;

/// A picture that was chosen, as it's sent.
pub struct Taken {
    pub name: String,
    pub picture: ai::Picture,
    dots: egui::ColorImage,
    shown: Option<egui::TextureHandle>,
}

impl Taken {
    /// Reads a picture, and makes a small one of it that has nothing else in it, such as where a photo was taken.
    pub fn read(path: &Path) -> Result<Taken, String> {
        let name = crate::app::file_name(path);
        let bad = || fill("arch.cant_read_picture", "{name} can't be read as a picture", &[("name", &name)]);
        if std::fs::metadata(path).map_err(|_| bad())?.len() > MOST_BYTES {
            return Err(fill("arch.picture_too_large", "{name} is larger than 20 MB", &[("name", &name)]));
        }
        let bytes = std::fs::read(path).map_err(|_| bad())?;
        let size = image::ImageReader::new(std::io::Cursor::new(&bytes)).with_guessed_format().ok().and_then(|r| r.into_dimensions().ok()).ok_or_else(bad)?;
        // it's all in memory while it's made smaller
        if u64::from(size.0) * u64::from(size.1) > 100_000_000 {
            return Err(fill("arch.picture_too_many", "{name} has too many dots. Make it smaller first.", &[("name", &name)]));
        }
        let all = raster::decode_upright(&bytes).ok_or_else(bad)?;
        let small = if size.0.max(size.1) > LONGEST { all.resize(LONGEST, LONGEST, image::imageops::FilterType::Triangle) } else { all };
        let dots = small.into_rgba8();
        let mut png = std::io::Cursor::new(vec![]);
        dots.write_to(&mut png, image::ImageFormat::Png).map_err(|_| bad())?;
        let data = base64::engine::general_purpose::STANDARD.encode(png.into_inner());
        let shown = egui::ColorImage::from_rgba_unmultiplied([dots.width() as usize, dots.height() as usize], dots.as_raw());
        Ok(Taken { name, picture: ai::Picture { mime: "image/png".into(), data }, dots: shown, shown: None })
    }

    /// Shows it as large as there's room. Gives where it is.
    pub fn show(&mut self, ui: &mut Ui, room: Vec2) -> Rect {
        let dots = &self.dots;
        let shown = self.shown.get_or_insert_with(|| ui.ctx().load_texture("read picture", dots.clone(), egui::TextureOptions::LINEAR));
        let size = shown.resolution_vec2();
        let size = size * (room.x / size.x).min(room.y / size.y).min(1.0);
        let (r, _) = ui.allocate_exact_size(size, Sense::hover());
        let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        ui.painter().rect_filled(r, 0.0, Color32::WHITE);
        ui.painter().image(shown.id(), r, whole, Color32::WHITE);
        ui.painter().rect_stroke(r, 0.0, ui.visuals().window_stroke, StrokeKind::Outside);
        r
    }
}

/// A proposal that's being looked at.
pub struct Review {
    project: u64,
    /// Which of those that wait it is. Nothing for a picture, which is gone when it's not taken over.
    from: Option<u64>,
    who: String,
    pub proposal: Proposal,
    pub choices: Vec<Choice>,
    draw: bool,
    picture: Option<Taken>,
    problem: Option<String>,
    /// What each of them is to the model, for this session and state of the project. It takes a while for large ones.
    seen: Option<((u64, u64), Vec<Seen>)>,
    looks: usize,
}

/// How many names of others are kept on this computer for one project.
const MOST_FOUND: usize = 10_000;

impl Review {
    /// How often it was worked out what's new, for tests.
    pub fn looks(&self) -> usize {
        self.looks
    }

    fn seen(&mut self, s: &Session) -> Vec<Seen> {
        let of = (s.number(), s.state());
        if self.seen.as_ref().is_none_or(|x| x.0 != of) {
            self.looks += 1;
            self.seen = Some((of, self.proposal.looked(s.model(), &self.choices)));
        }
        self.seen.as_ref().map(|x| x.1.clone()).unwrap_or_default()
    }

    pub fn of_picture(project: u64, proposal: Proposal, picture: Option<Taken>) -> Review {
        let choices = vec![Choice::Usual; proposal.items.len()];
        Review { project, from: None, who: String::new(), proposal, choices, draw: true, picture, problem: None, seen: None, looks: 0 }
    }

    /// The numbers of what isn't clear, for the picture and the list.
    fn numbers(&self, seen: &[Seen]) -> Vec<Option<usize>> {
        let mut n = 0;
        let mut one = |i: usize| {
            let unclear = matches!(seen[i], Seen::Waits(_)) && self.proposal.items[i].at.is_some();
            n += usize::from(unclear);
            unclear.then_some(n)
        };
        (0..seen.len()).map(&mut one).collect()
    }
}

/// A part of the list, with what's in it.
type Group = (&'static str, fn(&Seen) -> bool);

/// What a click in a row does.
enum Act {
    Choose(Choice),
    /// It's in this.
    PutIn(Id),
}

fn why_text(w: &Why) -> String {
    match w {
        Why::Unreadable => t("arch.why_unreadable", "It couldn't be read. Type its name, or leave it out.").into(),
        // said by whoever proposes it
        Why::Unsure(s) => visual(s),
        Why::Alike(_) => t("arch.why_alike", "Something with this name is elsewhere in the model").into(),
        Why::Taken(_) => t("arch.why_taken", "Something else has this name there").into(),
        Why::Parallel(_) => t("arch.why_parallel", "There's a connection between these already").into(),
        Why::NoPlace => t("arch.why_no_place", "It isn't clear what it belongs to").into(),
        Why::Waits => t("arch.why_waits", "It needs something above that isn't decided").into(),
        Why::Twice => t("arch.why_twice", "It's in here twice").into(),
        Why::Around => t("arch.why_around", "It has the name of what it's in. Give it another one, or leave it out.").into(),
    }
}

impl App {
    /// Keeps what an AI app proposes for the user to look at. Answers with what became of each.
    pub(crate) fn take_proposal(&mut self, project: u64, who: &str, mut proposal: Proposal) -> Value {
        let Some((m, id)) = self.projects.iter().find(|p| p.key == project).map(|p| (p.session.current().clone(), p.session.project().id.clone())) else { return Value::Null };
        proposal.remembered = self.architecture.local.of(&id).found;
        let seen = proposal.looked(&m, &[]);
        self.remember_found(&id, &m, &proposal, &seen);
        let one = |(i, s): (&Item, &Seen)| {
            let mut v = json!({ "id": i.handle });
            match s {
                Seen::New => v["status"] = json!("new"),
                Seen::Known(id, by) => {
                    v["status"] = json!("in_the_model");
                    v["record"] = json!(id);
                    v["found_by"] = json!(if *by == By::ExternalId { "id" } else { "name" });
                }
                Seen::Left => v["status"] = json!("left_out"),
                Seen::Waits(w) => {
                    v["status"] = json!("waiting");
                    v["why"] = json!(match w {
                        Why::Unreadable => "it has no name".into(),
                        Why::Unsure(s) => s.clone(),
                        Why::Alike(_) => "something with this name is elsewhere in the model".into(),
                        Why::Taken(_) => "something else has this name in the same place".into(),
                        Why::Parallel(_) => "there's a connection between these already".into(),
                        Why::NoPlace => "its parent or an end is missing, or doesn't fit".into(),
                        Why::Waits => "it needs another one that's waiting".into(),
                        Why::Twice => "it's in here twice".to_string(),
                        Why::Around => "it has the name of something it's in, which the model can't have".into(),
                    });
                    let kind = if matches!(i.what, What::Connection { .. }) { Kind::Connection } else { Kind::Object };
                    if let Why::Alike(l) | Why::Parallel(l) = w {
                        v["may_be"] = l.iter().map(|id| json!({ "id": id, "name": if kind == Kind::Object { m.path_of(id) } else { m.name_of(kind, id) } })).collect();
                    }
                }
            }
            v
        };
        let answer: Value = proposal.items.iter().zip(&seen).map(one).collect();
        let all = &mut self.architecture.assist.proposals;
        // a later one from the same source takes the place of the one before, with what was decided about that already
        let before = all.iter().find(|w| w.project == project && w.who == who && w.proposal.source == proposal.source);
        let decided = |i: &Item| {
            let at = before.and_then(|w| w.proposal.items.iter().position(|x| x.handle == i.handle).and_then(|n| w.choices.get(n)));
            at.filter(|c| **c != Choice::Take).cloned().unwrap_or_default()
        };
        let choices: Vec<Choice> = proposal.items.iter().map(decided).collect();
        all.retain(|w| !(w.project == project && w.who == who && w.proposal.source == proposal.source));
        if seen.iter().any(|s| matches!(s, Seen::New | Seen::Waits(_))) {
            let id = all.iter().map(|w| w.id + 1).max().unwrap_or(1);
            all.push(Waiting { id, project, who: who.into(), proposal, choices });
            if all.len() > MOST {
                all.remove(0);
            }
            let now = self.arch.as_ref().is_some_and(|v| v.project == project) && self.session().is_some_and(|s| *s.showing() == Showing::Current);
            // a flow that's being told isn't interrupted for it
            if self.dialog.is_none() && now && !self.is_playing() {
                self.open_proposal(project);
            }
        }
        answer
    }

    /// Keeps on this computer what was found by its name, so that it's found again when it has another one. The project gets it
    /// once something is taken over, as looking at something doesn't change that.
    fn remember_found(&mut self, project: &str, m: &Model, p: &Proposal, seen: &[Seen]) {
        let known = self.architecture.local.of(project).found;
        let mut found = known.clone();
        found.extend(p.to_remember(seen));
        found.retain(|_, id| m.objects.contains_key(id) || m.connections.contains_key(id) || m.domains.contains_key(id));
        // an app can call things whatever it likes, as often as it likes
        if found != known && found.len() <= MOST_FOUND {
            self.with_usage_of(project.into(), |u| u.found = found);
        }
    }

    /// Keeps what was decided so far, however the window is closed.
    fn note_review(&mut self, r: &Review) {
        if let Some(w) = self.architecture.assist.proposals.iter_mut().find(|w| Some(w.id) == r.from) {
            (w.proposal, w.choices) = (r.proposal.clone(), r.choices.clone());
        }
    }

    /// Shows the last one that waits for a project.
    pub fn open_proposal(&mut self, project: u64) {
        self.settle();
        // it's for how things are now
        if !self.show_state(Showing::Current) {
            return;
        }
        let Some(w) = self.architecture.assist.proposals.iter().rev().find(|w| w.project == project) else { return };
        let (proposal, choices) = (w.proposal.clone(), w.choices.clone());
        let r = Review { project, from: Some(w.id), who: w.who.clone(), proposal, choices, draw: true, picture: None, problem: None, seen: None, looks: 0 };
        self.dialog = Some(Dialog::Architecture(ArchitectureDialog::Review(Box::new(r))));
    }

    /// Returns whether it stays open.
    pub(super) fn review_dialog(&mut self, ui: &mut Ui, r: &mut Review) -> bool {
        if self.arch.as_ref().map(|v| v.project) != Some(r.project) {
            return false;
        }
        let Some(m) = self.session().map(|s| s.model().clone()) else { return false };
        let seen = self.session().map(|s| r.seen(s)).unwrap_or_default();
        let numbers = r.numbers(&seen);
        let room = ui.ctx().content_rect().size();
        let list = LIST.min(room.x - 80.0 - if r.picture.is_some() { PICTURE + 14.0 } else { 0.0 });
        let height = (room.y - 260.0).clamp(200.0, 520.0);
        ui.set_width(list + if r.picture.is_some() { PICTURE + 14.0 } else { 0.0 });
        let count = |f: fn(&Seen) -> bool| seen.iter().filter(|s| f(s)).count();
        let (new, waits) = (count(|s| *s == Seen::New), count(|s| matches!(s, Seen::Waits(_))));
        if r.picture.is_some() {
            ui.heading(fill("arch.read_from", "Read from {name}", &[("name", &r.proposal.source)]));
        } else {
            ui.heading(fill("arch.suggested_by", "Suggested by {who}", &[("who", &r.who)]));
            ui.label(RichText::new(fill("arch.made_from", "Made from {source}", &[("source", &r.proposal.source)])).weak());
        }
        let counts = [("new", &*new.to_string()), ("waits", &*waits.to_string()), ("known", &*count(|s| matches!(s, Seen::Known(..))).to_string())];
        wrapped(ui, &fill_plain("arch.review_counts", "New: {new}   Not clear: {waits}   Here already: {known}. Nothing is kept until you say so, and what isn't clear stays out unless you decide.", &counts), |t| t.size(12.0).weak());
        ui.add_space(4.0);
        let (mut act, mut typed) = (None, false);
        ui.horizontal_top(|ui| {
            if let Some(p) = &mut r.picture {
                ui.vertical(|ui| {
                    ui.set_width(PICTURE);
                    let at = p.show(ui, vec2(PICTURE, height));
                    for (i, item) in r.proposal.items.iter().enumerate() {
                        if let (Some(b), Some(n)) = (item.at, numbers[i]) {
                            mark(ui, at, b, n);
                        }
                    }
                });
                ui.add_space(6.0);
            }
            ui.vertical(|ui| {
                ui.set_width(list);
                ScrollArea::vertical().id_salt("proposed").max_height(height).min_scrolled_height(height).auto_shrink([false, true]).show(ui, |ui| {
                    ui.set_width(list - 14.0);
                    let groups: [Group; 4] = [
                        (t("arch.not_clear", "Not clear"), |s| matches!(s, Seen::Waits(_))),
                        (t("arch.new", "New"), |s| *s == Seen::New),
                        (t("arch.not_wanted", "Left out"), |s| *s == Seen::Left),
                        (t("arch.here_already", "Here already"), |s| matches!(s, Seen::Known(..))),
                    ];
                    for (name, fits) in groups {
                        let all: Vec<usize> = (0..seen.len()).filter(|i| fits(&seen[*i])).collect();
                        if all.is_empty() {
                            continue;
                        }
                        ui.add_space(4.0);
                        ui.label(RichText::new(format!("{name} ({})", all.len())).strong().size(13.0));
                        for i in all {
                            ui.push_id(i, |ui| {
                                let what = &mut r.proposal;
                                let (a, t) = self.proposed_row(ui, &m, what, i, &seen[i], numbers[i]);
                                act = a.map(|a| (i, a)).or(act.take());
                                typed |= t;
                            });
                        }
                    }
                });
            });
        });
        let changed = act.is_some() || typed;
        match act {
            Some((i, Act::Choose(c))) => (r.choices[i], r.problem) = (c, None),
            Some((i, Act::PutIn(p))) => {
                if let What::Object { parent, .. } = &mut r.proposal.items[i].what {
                    *parent = p;
                }
                r.problem = None;
            }
            None => {}
        }
        if changed {
            r.seen = None;
            self.note_review(r);
        }
        if let Some(p) = &r.problem {
            ui.colored_label(bad(ui), visual(p));
        }
        ui.add_space(6.0);
        ui.checkbox(&mut r.draw, t("arch.put_on_diagrams", "Put what's new on diagrams, with its connections"));
        ui.add_space(4.0);
        let mut keep = true;
        ui.horizontal(|ui| {
            // only what somebody said is noted then
            let named = r.choices.iter().any(|c| matches!(c, Choice::Is(_)));
            let label = if new == 0 && named { t("arch.remember_these", "Remember which these are").into() } else { fill("arch.take_over_count", "Take over {count}", &[("count", &new.to_string())]) };
            let some = new > 0 || named;
            if ui.add_enabled_ui(some, |ui| first_button(ui, &label, vec2(if new == 0 && named { 220.0 } else { 130.0 }, 28.0)).clicked()).inner {
                keep = !self.take_over(&m, r);
            }
            match r.from {
                Some(id) => {
                    keep &= !ui.button(t("arch.decide_later", "Decide later")).clicked();
                    if ui.button(t("arch.throw_away", "Throw it away")).clicked() {
                        self.architecture.assist.proposals.retain(|w| w.id != id);
                        keep = false;
                    }
                }
                None => keep &= !ui.button(t("buttons.cancel", "Cancel")).clicked(),
            }
        });
        keep
    }

    /// Does all that was decided as one step. Tells whether it was done.
    fn take_over(&mut self, m: &Model, r: &mut Review) -> bool {
        let (commands, created) = r.proposal.commands(m, &r.choices, r.draw, &mut new_id, now_ms());
        if let Err(e) = would(m, &commands, now_ms()) {
            r.problem = Some(e.message);
            return false;
        }
        let label = if r.picture.is_some() { format!("Read {}", r.proposal.source) } else { format!("Take over what {} suggested", r.who) };
        if !commands.is_empty() && !self.carry_out(&label, commands) {
            return false;
        }
        if let Some(id) = r.from {
            // the rest waits on, with what's there now being known, and what was left out staying that
            r.seen = None;
            let rest = self.session().map(|s| r.seen(s)).unwrap_or_default().iter().any(|s| matches!(s, Seen::Waits(_)));
            if rest {
                self.note_review(r);
            } else {
                self.architecture.assist.proposals.retain(|w| w.id != id);
            }
        }
        // a diagram with the first of them, if there's one. Of several it's the one that looks into what it's in
        let on = self.session().and_then(|s| {
            let away = |o: &Id, d: &Id| s.model().objects.get(o).and_then(|o| o.parent.as_ref()) != s.model().diagrams.get(d).map(|d| &d.scope);
            created.iter().find_map(|o| s.graph().shown_in(o).iter().min_by_key(|d| away(o, d)).cloned())
        });
        if let Some(d) = on {
            self.show_diagram(&d);
        }
        self.tell(fill("arch.taken_over_count", "Taken over: {count}", &[("count", &created.len().to_string())]));
        true
    }

    /// One thing that's proposed, with what there is to decide about it. Also tells whether its name was changed.
    fn proposed_row(&mut self, ui: &mut Ui, m: &Model, p: &mut Proposal, i: usize, seen: &Seen, number: Option<usize>) -> (Option<Act>, bool) {
        let (mut act, mut typed) = (None, false);
        let about = place_text(m, p, i);
        let item = &mut p.items[i];
        let open = matches!(seen, Seen::New | Seen::Waits(_));
        let faint = !open;
        ui.horizontal(|ui| {
            let (at, _) = ui.allocate_exact_size(vec2(20.0, 22.0), Sense::hover());
            match number {
                Some(n) => badge(ui, at.center(), n),
                None => {
                    let icon = match &item.what {
                        What::Domain => icons::FOLDER,
                        What::Object { kind, .. } => kind_icon(*kind),
                        What::Connection { .. } => icons::ARROW,
                    };
                    let ink = if faint { ui.visuals().weak_text_color() } else { ui.visuals().text_color() };
                    icons::paint(ui.painter(), Rect::from_center_size(at.center(), vec2(15.0, 15.0)), icon, ink, 1.2);
                }
            }
            if open {
                let label = fill_plain("arch.name_of_proposed", "Name of {id}", &[("id", &item.handle)]);
                let hint = t("arch.no_name_read", "Without a name");
                let e = ui.add(egui::TextEdit::singleline(&mut item.name).desired_width(190.0).hint_text(hint));
                e.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, &label));
                typed = e.changed();
                // whoever types a name has read it
                if e.changed() && item.at.is_some() && !item.name.trim().is_empty() {
                    item.unsure.clear();
                }
            } else {
                // it may have another name in the model by now
                let known = if let Seen::Known(id, _) = seen { [Kind::Domain, Kind::Object, Kind::Connection].iter().find_map(|k| m.get(*k, id)) } else { None };
                let name = known.map_or_else(|| item.name.clone(), |r| m.title(&r));
                let name = if name.is_empty() { t("arch.unnamed", "Without a name").to_string() } else { visual(&name) };
                ui.label(RichText::new(name).weak());
            }
            ui.add(egui::Label::new(RichText::new(about).size(12.0).weak()).truncate());
        });
        ui.indent("more", |ui| {
            for e in &item.evidence {
                let quote = if e.quote.is_empty() { String::new() } else { format!("  “{}”", e.quote.lines().next().unwrap_or_default().trim()) };
                ui.add(egui::Label::new(RichText::new(visual(&format!("{}{quote}", e.place()))).size(11.5).monospace().weak()).truncate());
            }
            if let Seen::Waits(w) = seen {
                ui.label(RichText::new(why_text(w)).size(12.0).color(bad(ui)));
            }
            ui.horizontal_wrapped(|ui| {
                let button = |ui: &mut Ui, label: &str| {
                    let b = ui.small_button(label);
                    b.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("{label}: {}", item.handle)));
                    b.clicked()
                };
                match seen {
                    Seen::Waits(w) => {
                        let others: &[Id] = match w {
                            Why::Alike(l) | Why::Parallel(l) => l,
                            Why::Taken(id) => std::slice::from_ref(id),
                            _ => &[],
                        };
                        for id in others.iter().take(3) {
                            let name = match m.objects.get(id) {
                                Some(o) => parent_name(m, o),
                                None => super::connection_name(m, id),
                            };
                            if button(ui, &fill("arch.its_this", "It's {name}", &[("name", &name)])) {
                                act = Some(Act::Choose(Choice::Is(id.clone())));
                            }
                        }
                        if matches!(w, Why::Unsure(_) | Why::Alike(_) | Why::Parallel(_)) && button(ui, t("arch.add_it", "Add it")) {
                            act = Some(Act::Choose(Choice::Take));
                        }
                        if button(ui, t("arch.leave_out", "Leave it out")) {
                            act = Some(Act::Choose(Choice::Leave));
                        }
                    }
                    Seen::New if button(ui, t("arch.leave_out", "Leave it out")) => act = Some(Act::Choose(Choice::Leave)),
                    Seen::Left if button(ui, t("arch.take_back", "Look at it again")) => act = Some(Act::Choose(Choice::Usual)),
                    Seen::Known(id, By::User) => {
                        let name = m.objects.get(id).map_or_else(|| super::connection_name(m, id), |o| parent_name(m, o));
                        ui.label(RichText::new(fill("arch.its_this", "It's {name}", &[("name", &name)])).size(12.0).weak());
                        if button(ui, t("arch.its_not", "It isn't")) {
                            act = Some(Act::Choose(Choice::Usual));
                        }
                    }
                    _ => {}
                }
            });
            if let (Seen::Waits(Why::NoPlace), What::Object { kind, .. }) = (seen, &item.what) {
                let all = m.objects.values().filter(|p| kind.fits_in(p.kind)).map(|p| (p.id.clone(), parent_name(m, p))).collect();
                let label = fill("arch.belongs_to", "What {name} belongs to", &[("name", &item.name)]);
                ui.scope(|ui| {
                    ui.set_max_width(300.0);
                    if let Some(Picked::One(p)) = search_pick(ui, &format!("place {}", item.handle), &label, None, t("arch.choose_place", "Choose what it belongs to"), all, false) {
                        act = Some(Act::PutIn(p));
                    }
                });
            }
        });
        (act, typed)
    }
}

/// What it is, and where it goes.
fn place_text(m: &Model, p: &Proposal, i: usize) -> String {
    let name = |handle: &str| {
        let item = p.items.iter().find(|x| x.handle == handle).map(|x| if x.name.is_empty() { handle.to_string() } else { x.name.clone() });
        item.or_else(|| m.domains.get(handle).map(|d| d.name.clone())).or_else(|| m.objects.get(handle).map(|o| if o.kind == ObjectKind::Root { m.name_of(Kind::Object, &o.id) } else { o.name.clone() })).unwrap_or_else(|| handle.into())
    };
    match &p.items[i].what {
        What::Domain => t("arch.domain", "Domain").into(),
        What::Object { kind, parent } if parent.is_empty() => kind_word(*kind).into(),
        What::Object { kind, parent } => fill("arch.kind_in", "{kind} in {parent}", &[("kind", kind_word(*kind)), ("parent", &name(parent))]),
        What::Connection { from, to, .. } => super::from_to(&name(from), &name(to)),
    }
}

/// A place on the picture, with its number.
fn mark(ui: &Ui, picture: Rect, b: [f32; 4], n: usize) {
    let at = picture.min + vec2(b[0] * picture.width(), b[1] * picture.height());
    let r = Rect::from_min_size(at, vec2(b[2] * picture.width(), b[3] * picture.height())).expand(3.0);
    ui.painter().rect_stroke(r.intersect(picture), 4.0, Stroke::new(2.0, accent(false)), StrokeKind::Middle);
    badge(ui, r.left_top().max(picture.min + vec2(9.0, 9.0)), n);
}

fn badge(ui: &Ui, at: egui::Pos2, n: usize) {
    ui.painter().circle_filled(at, 9.0, accent(false));
    ui.painter().text(at, egui::Align2::CENTER_CENTER, n.to_string(), FontId::proportional(11.0), Color32::WHITE);
}

