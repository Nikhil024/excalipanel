//! The window that finds anything in the project, or only on the diagram in front.

use super::flows::FLOWS;
use super::objects::square;
use super::table::cell;
use super::{App, ArchitectureDialog, Page};
use crate::app::Dialog;
use crate::architecture::Kind;
use crate::architecture::search::{Hit, Target, search};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::ui::accent;
use egui::{Key, Modifiers, RichText, Sense, Ui, vec2};

/// More than this nobody goes through.
const MOST: usize = 200;

#[derive(Clone, Debug, Default)]
pub struct Search {
    pub text: String,
    /// Only on the diagram in front.
    pub here: bool,
    at: usize,
    found: Vec<Hit>,
    /// What was looked for, and in which state of the project. That tells when it has to be done again.
    of: Option<(String, bool, u64)>,
}

impl App {
    pub fn ask_search(&mut self) {
        if self.arch.is_none() {
            return;
        }
        self.settle();
        self.dialog = Some(Dialog::Architecture(ArchitectureDialog::Search(Search::default())));
    }

    /// Goes to something that was found. `table` leads to its row instead of a diagram.
    pub fn go_to(&mut self, target: &Target, table: bool) {
        match target {
            Target::Object(id) if table || !self.show_where(Kind::Object, id, None) => self.show_row(Kind::Object, id),
            Target::Connection(id) if table || !self.show_where(Kind::Connection, id, None) => self.show_row(Kind::Connection, id),
            Target::Object(_) | Target::Connection(_) => {}
            Target::Diagram(id) => self.show_diagram(id),
            Target::Domain(id) => self.diagrams_of_domain(id),
            Target::Flow(id) => self.show_flow(id, None),
            Target::Step { flow, step } => self.show_flow(flow, Some(step)),
            Target::Decision(id) => self.show_decision(id),
            Target::Environment(id) => self.show_environments(Some(id)),
            Target::Contract(id) => self.show_written(Kind::Contract, id),
            Target::Channel(id) => self.show_written(Kind::Channel, id),
            Target::Document(id) => self.show_written(Kind::Document, id),
            Target::Memory(id) => self.show_memory(id),
            Target::Draft { draft, diagram } => {
                if self.show_state(crate::architecture::Showing::Draft(draft.clone())) {
                    self.show_diagram(diagram);
                }
            }
        }
    }

    /// Returns whether it stays open.
    pub(super) fn search_dialog(&mut self, ui: &mut Ui, q: &mut Search) -> bool {
        const WIDTH: f32 = 560.0;
        ui.set_width(WIDTH);
        ui.set_height((ui.ctx().content_rect().height() - 120.0).min(480.0));
        let mut step = 0i32;
        let (enter, table) = ui.input_mut(|i| {
            step += i.consume_key(Modifiers::NONE, Key::ArrowDown) as i32;
            step -= i.consume_key(Modifiers::NONE, Key::ArrowUp) as i32;
            (i.key_pressed(Key::Enter), i.modifiers.shift)
        });
        ui.scope(|ui| {
            let label = t("arch.search_all", "Search objects, connections, diagrams and flows...");
            let edit = crate::ui::search_box(ui, &mut q.text, label, WIDTH);
            let now = q.text.clone();
            edit.widget_info(|| {
                let mut w = egui::WidgetInfo::text_edit(true, &now, &now, "");
                w.label = Some(label.into());
                w
            });
            if !edit.has_focus() {
                edit.request_focus();
            }
        });
        let Some(s) = self.session() else { return false };
        let state = s.state();
        let d = self.diagram();
        q.here &= d.is_some();
        if q.of.as_ref() != Some(&(q.text.clone(), q.here, state)) {
            q.found = search(s.project(), s.model(), s.graph(), &q.text, d.as_deref().filter(|_| q.here));
            if !q.here {
                q.found.extend(self.found_memories(&q.text));
                q.found.sort_by_key(|h| h.rank);
            }
            q.of = Some((q.text.clone(), q.here, state));
            q.at = 0;
        }
        ui.horizontal(|ui| {
            if let Some(d) = &d {
                ui.checkbox(&mut q.here, fill("arch.only_on", "Only on {name}", &[("name", &d.name)]));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if !q.text.trim().is_empty() {
                    ui.label(RichText::new(fill("arch.n_found", "{n} found", &[("n", &q.found.len().to_string())])).size(12.0).weak());
                }
            });
        });
        let n = q.found.len().min(MOST);
        if n > 0 {
            q.at = (q.at.min(n - 1) as i32 + step).rem_euclid(n as i32) as usize;
        }
        let mut chosen = (enter && n > 0).then_some((q.at, table));
        egui::ScrollArea::vertical().auto_shrink(false).max_height(ui.available_height() - 24.0).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            if q.text.trim().is_empty() {
                ui.add_space(20.0);
                ui.label(RichText::new(t("arch.search_about", "Type a part of a name. Words of what it's in help as well, such as “orders shop”.")).weak());
            } else if n == 0 {
                ui.add_space(20.0);
                ui.label(RichText::new(t("search.noMatch", "No matches found...")).weak());
            }
            for (i, h) in q.found.iter().take(MOST).enumerate() {
                let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width() - 8.0, 40.0), Sense::CLICK);
                let (icon, about) = self.kind_of_hit(h);
                resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, i == q.at, format!("{}, {about}, {}", h.name, h.place)));
                let v = ui.visuals().clone();
                if i == q.at || resp.hovered() {
                    ui.painter().rect_filled(r, 6.0, if i == q.at { v.widgets.active.bg_fill } else { v.widgets.inactive.bg_fill });
                }
                icons::paint(ui.painter(), square(r.left() + 17.0, r, 17.0), icon, accent(v.dark_mode), 1.2);
                let line = |top: f32, bottom: f32, right: f32| egui::Rect::from_min_max(egui::pos2(r.left() + 34.0, r.top() + top), egui::pos2(r.right() - right, r.top() + bottom));
                cell(ui.painter(), line(3.0, 22.0, 150.0), &visual(&h.name), v.text_color(), 13.5);
                cell(ui.painter(), line(21.0, 37.0, 10.0), &visual(&h.place), v.weak_text_color(), 11.5);
                let kind = ui.painter().layout_no_wrap(visual(&about), egui::FontId::proportional(11.5), v.weak_text_color());
                ui.painter().galley(egui::pos2(r.right() - 10.0 - kind.size().x, r.top() + 5.0), kind, v.weak_text_color());
                if resp.clicked() {
                    chosen = Some((i, ui.input(|i| i.modifiers.shift)));
                }
                if step != 0 && i == q.at {
                    resp.scroll_to_me(None);
                }
            }
        });
        ui.label(RichText::new(t("arch.search_keys", "Enter shows it on a diagram, Shift+Enter in its table")).size(11.5).weak());
        let Some((i, table)) = chosen else { return true };
        let target = q.found[i].target.clone();
        self.go_to(&target, table);
        false
    }

    fn kind_of_hit(&self, h: &Hit) -> (&'static str, String) {
        let nowhere = |n: usize, word: String| match n {
            0 => format!("{word}, {}", t("arch.gap_diagram", "On no diagram").to_lowercase()),
            _ => word,
        };
        let s = self.session();
        match &h.target {
            Target::Object(id) => {
                let (o, n) = s.and_then(|s| Some((s.model().objects.get(id)?, s.graph().shown_in(id).len()))).unzip();
                {
                    let m = s.map(|s| s.model());
                    let words = o.zip(m).map_or(String::new(), |(o, m)| crate::architecture::view::type_name(m, o));
                    (o.zip(m).map_or("", |(o, m)| super::shown_icon(m, o)), nowhere(n.unwrap_or(0), words))
                }
            }
            Target::Connection(id) => (Page::Connections.icon(), nowhere(s.map_or(0, |s| s.graph().drawn_in(id).len()), t("arch.connection", "Connection").into())),
            Target::Diagram(_) => (icons::DIAGRAM, t("arch.diagram", "Diagram").into()),
            Target::Draft { .. } => (super::history::PROPOSAL, t("arch.draft_diagram", "Diagram of a proposal").into()),
            Target::Decision(_) => (super::decisions::DECISION, t("arch.decision", "Decision").into()),
            Target::Flow(_) => (FLOWS, t("arch.flow", "Flow").into()),
            Target::Step { .. } => (FLOWS, t("arch.step", "Step").into()),
            Target::Environment(_) => (super::environments::RUNS, t("arch.environment", "Environment").into()),
            Target::Contract(_) => (super::contracts::CONTRACT, t("arch.contract", "Contract").into()),
            Target::Channel(_) => (super::channels::CHANNEL, t("arch.channel", "Channel").into()),
            Target::Document(_) => (super::documents::DOCUMENT, t("arch.document", "Document").into()),
            Target::Memory(_) => (super::memory::MEMORY, t("arch.memory_one", "Memory").into()),
            Target::Domain(_) => (icons::FOLDER, t("arch.domain", "Domain").into()),
        }
    }
}
