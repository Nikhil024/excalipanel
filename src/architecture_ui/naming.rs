//! Naming a record in a text: a list that comes while something is typed after a `#`, for the keyboard and the mouse.

use super::{App, kind_icon};
use crate::architecture::mentions::{self, Candidate};
use crate::architecture::{Id, Kind, Model};
use crate::icons;
use crate::lang::{t, visual};
use crate::ui::accent;
use egui::text::{CCursor, CCursorRange};
use egui::{Context, Key, Modifiers, Order, Rect, Response, Sense, TextEdit, Ui, pos2, vec2};
use std::ops::Range;

const MOST: usize = 8;
const WIDTH: f32 = 330.0;
const ROW: f32 = 26.0;

/// The list, as long as there's one.
#[derive(Default)]
pub struct Naming {
    field: Option<egui::Id>,
    typed: Range<usize>,
    /// What it was made for: what's typed, and which state of the project.
    of: (String, u64),
    list: Vec<Candidate>,
    /// Of each of these.
    icons: Vec<&'static str>,
    at: usize,
    /// What was typed when somebody closed it. It stays closed for that.
    shut: Option<String>,
    /// Where it is.
    rect: Option<Rect>,
}

impl Naming {
    pub fn candidates(&self) -> &[Candidate] {
        &self.list
    }

    /// Whether somebody is about to click something in it, so that the field isn't left yet.
    fn holds(&self, ctx: &Context, field: egui::Id) -> bool {
        let over = || ctx.input(|i| i.pointer.interact_pos()).zip(self.rect).is_some_and(|(p, r)| r.contains(p));
        self.field == Some(field) && ctx.input(|i| i.pointer.any_down() || i.pointer.any_released()) && over()
    }
}

/// The icon of what's named.
pub(super) fn icon_of(m: &Model, kind: Kind, id: &str) -> &'static str {
    match kind {
        Kind::Object => m.objects.get(id).map_or(icons::CLOSE, |o| kind_icon(o.kind)),
        Kind::Connection => icons::ARROW,
        Kind::Decision => super::decisions::DECISION,
        Kind::Document => super::documents::DOCUMENT,
        Kind::Contract => super::contracts::CONTRACT,
        Kind::Channel => super::channels::CHANNEL,
        _ => icons::DIAGRAM,
    }
}

fn set_cursor(ctx: &Context, field: egui::Id, at: usize) {
    let mut state = egui::text_edit::TextEditState::load(ctx, field).unwrap_or_default();
    state.cursor.set_char_range(Some(CCursorRange::one(CCursor::new(at))));
    state.store(ctx, field);
    ctx.memory_mut(|m| m.request_focus(field));
}

impl App {
    /// A field for a text in which records can be named. Gives how it is, and whether it's still being typed in. `own` is what the text is
    /// of, which it can't name.
    pub(super) fn naming_field(&mut self, ui: &mut Ui, field: egui::Id, text: &mut String, own: &str, edit: impl FnOnce(&mut String) -> TextEdit<'_>) -> (Response, bool) {
        let ctx = ui.ctx().clone();
        let mut picked = None;
        if self.architecture.naming.field == Some(field) && !self.architecture.naming.list.is_empty() && ctx.memory(|m| m.has_focus(field)) {
            let n = &mut self.architecture.naming;
            let key = |k: Key| ctx.input_mut(|i| i.consume_key(Modifiers::NONE, k));
            if key(Key::ArrowDown) {
                n.at = (n.at + 1) % n.list.len();
            }
            if key(Key::ArrowUp) {
                n.at = (n.at + n.list.len() - 1) % n.list.len();
            }
            if key(Key::Enter) || key(Key::Tab) {
                picked = n.list.get(n.at).cloned();
            }
        }
        let n = &mut self.architecture.naming;
        // the field has lost the keyboard by then, as escape takes it away from everything
        if n.field == Some(field) && !n.list.is_empty() && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            n.shut = Some(n.of.0.clone());
            n.list.clear();
            ctx.memory_mut(|m| m.request_focus(field));
        }
        if let Some(c) = picked {
            self.name_it(&ctx, field, text, &c);
        }
        let out = edit(text).id(field).show(ui);
        let resp = out.response.response.clone();
        let focus = resp.has_focus();
        let held = self.architecture.naming.holds(&ctx, field);
        if focus {
            let cursor = out.cursor_range.map(|r| r.primary.index);
            let typed = cursor.and_then(|c| mentions::typing(text, usize::from(c)));
            self.look_for_names(field, text, typed, own);
        } else if !held && self.architecture.naming.field == Some(field) {
            self.architecture.naming = Naming::default();
        }
        if self.architecture.naming.field == Some(field) && !self.architecture.naming.list.is_empty() {
            let from = self.architecture.naming.typed.start;
            let at = out.galley.pos_from_cursor(CCursor::new(from)).translate(out.galley_pos.to_vec2());
            if let Some(c) = self.names_list(&ctx, at.left_bottom()) {
                self.name_it(&ctx, field, text, &c);
            }
        }
        (resp, focus || held)
    }

    fn look_for_names(&mut self, field: egui::Id, text: &str, typed: Option<Range<usize>>, own: &str) {
        let Some(typed) = typed else {
            if self.architecture.naming.field == Some(field) {
                self.architecture.naming = Naming::default();
            }
            return;
        };
        let word: String = text.chars().skip(typed.start + 1).take(typed.len().saturating_sub(1)).collect();
        let Some(s) = self.session() else { return };
        let of = (word, s.state());
        let n = &self.architecture.naming;
        if n.field == Some(field) && n.of == of && n.typed == typed {
            return;
        }
        let shut = n.shut.clone().filter(|s| of.0.starts_with(s.as_str()));
        let list = if shut.is_some() { vec![] } else { mentions::candidates(s.model(), &of.0, own, MOST) };
        let icons = list.iter().map(|c| icon_of(s.model(), c.kind, &c.id)).collect();
        self.architecture.naming = Naming { field: Some(field), typed, of, list, icons, at: 0, shut, rect: None };
    }

    fn name_it(&mut self, ctx: &Context, field: egui::Id, text: &mut String, c: &Candidate) {
        let typed = std::mem::take(&mut self.architecture.naming).typed;
        let (new, at) = mentions::put(text, typed, &mentions::written(&c.name, c.kind, &c.id));
        *text = new;
        set_cursor(ctx, field, at);
    }

    /// The list below what's typed. Gives what was clicked.
    fn names_list(&mut self, ctx: &Context, at: egui::Pos2) -> Option<Candidate> {
        let n = &mut self.architecture.naming;
        let mut clicked = None;
        let height = n.list.len() as f32 * ROW + 12.0;
        let screen = ctx.content_rect();
        // above it if there's no room below
        let top = if at.y + height + 6.0 > screen.bottom() { at.y - height - 24.0 } else { at.y + 4.0 };
        let left = at.x.min(screen.right() - WIDTH - 12.0).max(screen.left() + 4.0);
        let area = egui::Area::new(egui::Id::unique("naming")).order(Order::Tooltip).fixed_pos(pos2(left, top)).constrain(true);
        let r = area.show(ctx, |ui| {
            egui::Frame::popup(ui.style()).inner_margin(6).show(ui, |ui| {
                ui.set_width(WIDTH - 12.0);
                ui.spacing_mut().item_spacing.y = 0.0;
                for (i, (c, icon)) in n.list.iter().zip(&n.icons).enumerate() {
                    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
                    let word = super::history::kind_word(c.kind);
                    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, i == n.at, format!("{}, {word}", c.name)));
                    let v = ui.visuals();
                    if i == n.at || resp.hovered() {
                        ui.painter().rect_filled(r, 5.0, if i == n.at { v.widgets.active.bg_fill } else { v.widgets.inactive.bg_fill });
                    }
                    icons::paint(ui.painter(), super::objects::square(r.left() + 13.0, r, 15.0), icon, accent(v.dark_mode), 1.2);
                    let about = if c.within.is_empty() { word.to_string() } else { c.within.clone() };
                    let room = r.with_min_x(r.left() + 28.0).with_max_x(r.right() - 6.0);
                    let w = super::table::cell(ui.painter(), room, &visual(&c.name), v.text_color(), 13.0);
                    super::table::cell(ui.painter(), room.with_min_x(room.left() + w + 10.0), &visual(&about), v.weak_text_color(), 11.5);
                    if resp.clicked() {
                        clicked = Some(c.clone());
                    }
                }
            });
        });
        n.rect = Some(r.response.rect);
        clicked
    }

    /// Goes to a record that's named somewhere, or that something is linked with.
    pub(super) fn go_to_record(&mut self, kind: Kind, id: &Id) {
        self.settle();
        // whatever was written in is done
        self.architecture.writing = None;
        use crate::architecture::search::Target;
        match kind {
            Kind::Contract | Kind::Channel | Kind::Document => self.show_written(kind, id),
            Kind::Object => self.go_to(&Target::Object(id.clone()), false),
            Kind::Connection => self.go_to(&Target::Connection(id.clone()), false),
            Kind::Diagram => self.show_diagram(id),
            Kind::Decision => self.show_decision(id),
            _ => {}
        }
    }

    /// A link that was clicked in a text: to a record, an attached file, or somewhere else.
    pub(super) fn follow_link(&mut self, link: &str) {
        if let Some((kind, id)) = mentions::read(link) {
            return self.go_to_record(kind, &id);
        }
        match mentions::attached(link) {
            Some(id) => self.save_attachment(id),
            None => self.ask_open(link),
        }
    }

    /// What a text says, with the names that records have now. Those that are gone are said to be.
    pub(super) fn read_text(&self, text: &str) -> Vec<crate::architecture::markdown::Block> {
        let mut b = crate::architecture::markdown::parse(text);
        if let Some(s) = self.session() {
            let gone = |name: &str| format!("{name} ({})", t("arch.is_gone", "gone"));
            mentions::resolve(&mut b, &|k, i| mentions::name(s.model(), k, i), &gone);
        }
        b
    }
}
