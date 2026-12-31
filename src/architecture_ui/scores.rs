//! How complete a landscape, a domain or a diagram is, and how right it's thought to be: the numbers, what brings them down, and the way there.
//! How they're worked out is in `architecture::score`.

use super::objects::gap_word;
use super::{App, Page, connection_name, kind_icon};
use crate::architecture::score::{About, Complete, LONG, Right, Share, complete, right};
use crate::architecture::{Graph, Id, Kind, Range};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::model::now_ms;
use crate::ui::{accent, icon_button, wrapped};
use egui::{FontId, Rect, RichText, Sense, Stroke, Ui, pos2, vec2};
use std::sync::Arc;

const DAY: i64 = 24 * 60 * 60 * 1000;
/// So many of each reason are listed by name.
const MOST: usize = 6;

/// Both numbers. How right it is isn't known before a server said what people did and said.
pub struct Scores {
    pub complete: Complete,
    pub right: Option<Right>,
}

/// What they were worked out for: the model, the place, what people say, and the minute.
type Key = (Arc<Graph>, About, (usize, u64), i64, bool);

#[derive(Default)]
pub struct Scored {
    kept: Option<(Key, Arc<Scores>)>,
    /// The diagram that the page is about, and not all of the landscape.
    pub(super) diagram: Option<Id>,
}

fn percent(s: Share) -> String {
    s.percent().map_or("–".into(), |p| format!("{p} %"))
}

/// A number with what it's a share of, and a bar.
fn meter(ui: &mut Ui, name: &str, s: Option<Share>, about: &str) {
    let width = ui.available_width();
    let (r, resp) = ui.allocate_exact_size(vec2(width, 74.0), Sense::hover());
    let number = s.map_or("…".into(), percent);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, format!("{name}: {number}. {about}")));
    let v = ui.visuals().clone();
    let p = ui.painter();
    p.text(r.left_top(), egui::Align2::LEFT_TOP, name, FontId::proportional(13.0), v.text_color());
    let g = p.layout_no_wrap(number, FontId::proportional(27.0), v.text_color());
    let w = g.size().x;
    p.galley(pos2(r.left(), r.top() + 17.0), g, v.text_color());
    super::table::cell(p, Rect::from_min_max(pos2(r.left() + w + 12.0, r.top() + 28.0), pos2(r.right(), r.top() + 48.0)), about, v.weak_text_color(), 12.5);
    let bar = Rect::from_min_size(pos2(r.left(), r.bottom() - 17.0), vec2(width, 7.0));
    p.rect(bar, 3.5, v.widgets.inactive.bg_fill, Stroke::NONE, egui::StrokeKind::Inside);
    if let Some(s) = s.filter(|s| s.of > 0) {
        let part = (s.of - s.missing.min(s.of)) as f32 / s.of as f32;
        if part > 0.0 {
            p.rect_filled(bar.with_max_x(bar.left() + (width * part).max(7.0)), 3.5, accent(v.dark_mode));
        }
    }
}

impl App {
    /// The numbers for a place, worked out again when something they go by is another one.
    pub fn scores(&mut self, about: &About) -> Option<Arc<Scores>> {
        let uses = self.everybody_in(Range::All);
        let shared = self.shared().is_some();
        let known = !shared || uses.is_some() && self.talk().is_some_and(|t| t.known);
        let said = self.talk().map_or((0, 0), |t| (t.threads.len(), t.threads.values().map(|x| x.revision + u64::from(x.resolved.is_some())).sum()));
        let g = self.session()?.graph().clone();
        let now = now_ms();
        let key: Key = (g, about.clone(), said, now / 60_000, known);
        if let Some((k, s)) = &self.architecture.scored.kept
            && Arc::ptr_eq(&k.0, &key.0) && (&k.1, k.2, k.3, k.4) == (&key.1, key.2, key.3, key.4)
        {
            return Some(s.clone());
        }
        let s = self.session()?;
        let usage = self.usage();
        let seen = |id: &Id| match &uses {
            Some(all) => all.get(id).map(|u| u.last),
            None => usage.opened.last().iter().find(|l| l.0 == *id).map(|l| l.1).or_else(|| usage.opened.last_day(id).map(|d| d * DAY)),
        };
        let threads = self.talk().into_iter().flat_map(|t| t.threads.values());
        let right = known.then(|| right(s.model(), s.graph(), about, threads, seen, now));
        let out = Arc::new(Scores { complete: complete(s.model(), s.graph(), about), right });
        self.architecture.scored.kept = Some((key, out.clone()));
        Some(out)
    }

    /// Both in a line, which leads to what they're made of.
    pub(super) fn scores_line(&mut self, ui: &mut Ui, about: &About) {
        let Some(s) = self.scores(about) else { return };
        if s.complete.share.of == 0 {
            return;
        }
        let right = s.right.as_ref().map_or("…".into(), |r| percent(r.share));
        let text = fill("arch.both_scores", "Complete: {complete}   Thought to be right: {right}", &[("complete", &percent(s.complete.share)), ("right", &right)]);
        let b = ui.button(text).on_hover_text(t("arch.both_scores_about", "What these are made of, and what brings them down"));
        if b.clicked() {
            self.show_health(if let About::Diagram(d) = about { Some(d.clone()) } else { None });
        }
    }

    /// Opens the page with what isn't right or isn't known, for all of it or only for a diagram.
    pub fn show_health(&mut self, diagram: Option<Id>) {
        self.turn_to(Page::Health);
        self.architecture.scored.diagram = diagram;
    }

    /// Which diagram the page is about, if it's only one.
    pub(super) fn health_diagram(&mut self) -> Option<Id> {
        let d = self.architecture.scored.diagram.clone()?;
        let there = self.session().is_some_and(|s| s.model().diagrams.contains_key(&d));
        if !there {
            self.architecture.scored.diagram = None;
        }
        there.then_some(d)
    }

    pub(super) fn complete_part(&mut self, ui: &mut Ui, s: &Scores) {
        let x = s.complete.share;
        let about = fill("arch.known_of", "{n} of {all} things to know are known", &[("n", &(x.of - x.missing).to_string()), ("all", &x.of.to_string())]);
        meter(ui, t("arch.how_complete", "How complete it is"), Some(x), &about);
    }

    pub(super) fn right_part(&mut self, ui: &mut Ui, s: &Scores) {
        let Some(r) = &s.right else {
            return meter(ui, t("arch.how_right", "How right it's thought to be"), None, t("arch.asking", "Asking the server…"));
        };
        let x = r.share;
        let about = fill("arch.undoubted", "{n} of {all} without a reason to doubt them", &[("n", &(x.of - x.missing).to_string()), ("all", &x.of.to_string())]);
        meter(ui, t("arch.how_right", "How right it's thought to be"), Some(x), &about);
        if !r.said.is_empty() {
            let one = if self.architecture.scored.diagram.is_some() || r.said.len() == 1 { r.said.first().cloned() } else { None };
            if Self::way(ui, super::comments::TALK, &fill("arch.doubts_said", "Open questions and inaccuracies: {n}", &[("n", &r.said.len().to_string())]), true) {
                match one {
                    Some(id) => self.show_thread(&ui.ctx().clone(), &id),
                    None => self.turn_to(Page::Comments),
                }
            }
        }
        let months = (LONG / 30).to_string();
        self.things_part(ui, &fill("arch.long_unseen", "Not opened or changed for {n} months: {count}", &[("n", &months), ("count", &r.unseen.len().to_string())]), &r.unseen);
        let used: Vec<(Kind, Id)> = r.in_use.iter().map(|i| (Kind::Object, i.clone())).collect();
        self.things_part(ui, &fill("arch.removed_in_use", "Removed, but still in use: {count}", &[("count", &used.len().to_string())]), &used);
    }

    /// Things by their names under what's to be said of them, each leading to it.
    pub(super) fn things_part(&mut self, ui: &mut Ui, title: &str, all: &[(Kind, Id)]) {
        if all.is_empty() {
            return;
        }
        super::inspector::head(ui, title);
        let mut to = None;
        for (kind, id) in all.iter().take(MOST) {
            let Some(m) = self.session().map(|s| s.model()) else { return };
            let (icon, name) = match kind {
                Kind::Diagram => (icons::DIAGRAM, m.name_of(Kind::Diagram, id)),
                Kind::Connection => (Page::Connections.icon(), connection_name(m, id)),
                _ => (m.objects.get(id).map_or(icons::DIAGRAM, |o| kind_icon(o.kind)), m.path_of(id)),
            };
            if Self::way(ui, icon, &visual(&name), true) {
                to = Some((*kind, id.clone()));
            }
        }
        if all.len() > MOST {
            ui.label(RichText::new(fill("arch.and_more", ", and {count} more", &[("count", &(all.len() - MOST).to_string())]).trim_start_matches(", ")).size(12.0).weak());
        }
        match to {
            Some((Kind::Diagram, id)) => self.show_diagram(&id),
            Some((kind, id)) => {
                let on = self.architecture.scored.diagram.clone();
                if !self.show_where(kind, &id, on.as_deref()) {
                    self.show_row(kind, &id);
                }
            }
            None => {}
        }
    }

    /// The page for one diagram. What's missing is listed by name, as the tables can't be narrowed to a diagram.
    pub(super) fn diagram_health(&mut self, ui: &mut Ui, id: &Id) {
        let name = self.session().map(|s| s.model().name_of(Kind::Diagram, id)).unwrap_or_default();
        ui.horizontal(|ui| {
            ui.label(RichText::new(visual(&fill("arch.only_diagram", "Only the diagram {name}", &[("name", &name)]))).size(15.0).strong());
            if icon_button(ui, icons::CLOSE, t("arch.all_of_it", "All of the landscape"), false, true, 24.0, "").clicked() {
                self.architecture.scored.diagram = None;
            }
        });
        ui.add_space(6.0);
        let Some(s) = self.scores(&About::Diagram(id.clone())) else { return };
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            let width = ((ui.available_width() - 30.0) / 2.0).min(460.0);
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 30.0;
                ui.vertical(|ui| {
                    ui.set_width(width);
                    self.complete_part(ui, &s);
                    for (kind, gap, l) in &s.complete.gaps {
                        let of = if *kind == Kind::Object { t("arch.objects", "Objects") } else { t("arch.connections", "Connections") };
                        let all: Vec<(Kind, Id)> = l.iter().map(|i| (*kind, i.clone())).collect();
                        self.things_part(ui, &format!("{of}: {}: {}", gap_word(*gap).to_lowercase(), l.len()), &all);
                    }
                    if s.complete.gaps.is_empty() {
                        ui.label(RichText::new(t("arch.all_known", "Nothing is missing")).weak());
                    }
                });
                ui.vertical(|ui| {
                    ui.set_width(width);
                    self.right_part(ui, &s);
                });
            });
            Self::how_scored(ui);
        });
    }

    /// How the numbers come about, for whoever asks.
    pub(super) fn how_scored(ui: &mut Ui) {
        ui.add_space(8.0);
        egui::CollapsingHeader::new(RichText::new(t("arch.how_scored", "How these numbers are worked out")).size(12.5)).id_salt("how scored").show(ui, |ui| {
            let a = "Complete: of all that can be told about each object and connection, how much is. That's a caption, a description, a technology, a team, a diagram it's on and one of what's in it, and for connections a name, a description, a technology and a diagram. Each counts as one, as nobody can say for others which they'd miss most.";
            let b = "Right: of all objects, connections and diagrams, how many nobody has a reason to doubt. A reason is an open question or inaccuracy, that nobody opened or changed it for half a year, or that it's said to be removed and something still uses it. Something with several reasons counts once. In a file, what was opened is only known of this computer, and there are no comments.";
            let c = "They're rounded down, so 100 % is only there if nothing is left.";
            for text in [t("arch.scored_complete", a), t("arch.scored_right", b), t("arch.scored_down", c)] {
                wrapped(ui, text, |t| t.size(12.5).weak());
                ui.add_space(3.0);
            }
        });
    }
}
