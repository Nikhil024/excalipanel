//! What the tables of the pages share: heads that sort, rows of which only those in view are laid out, and choosing
//! several with Ctrl and Shift.

use crate::architecture::Id;
use crate::architecture::inventory::{Column, Sort};
use crate::icons;
use crate::lang::fill;
use crate::ui::accent;
use egui::{Color32, FontId, Key, Modifiers, Painter, Rect, Response, ScrollArea, Sense, Stroke, Ui, pos2, vec2};

pub(super) const ROW: f32 = 30.0;

/// The rows that are chosen, the one that was last at the end.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Chosen {
    pub ids: Vec<Id>,
    /// Where a range starts that's made with Shift.
    from: Option<Id>,
    /// Where the arrow keys go on from.
    at: Option<Id>,
}

impl Chosen {
    pub fn has(&self, id: &str) -> bool {
        self.ids.iter().any(|i| i == id)
    }

    /// The only one that's chosen.
    pub fn one(&self) -> Option<&Id> {
        if let [id] = &self.ids[..] { Some(id) } else { None }
    }

    pub fn only(&mut self, id: &str) {
        *self = Chosen { ids: vec![id.into()], from: Some(id.into()), at: Some(id.into()) };
    }

    pub fn clear(&mut self) {
        *self = Chosen::default();
    }

    /// Forgets those that are gone.
    pub fn keep(&mut self, there: impl Fn(&Id) -> bool) {
        self.ids.retain(&there);
        self.from = self.from.take().filter(&there);
        self.at = self.at.take().filter(&there);
    }

    fn range(&mut self, rows: &[Id], id: &str) {
        let at = |id: &str| rows.iter().position(|r| r == id);
        let from = self.from.as_deref().and_then(at).or_else(|| at(id));
        if let (Some(a), Some(b)) = (from, at(id)) {
            self.ids = rows[a.min(b)..=a.max(b)].to_vec();
            self.from = Some(rows[a].clone());
        }
        self.at = Some(id.into());
    }

    /// A click on a row. Ctrl adds it or takes it away, and Shift chooses all from the last one to it.
    pub fn click(&mut self, rows: &[Id], id: &str, m: Modifiers) {
        if m.shift {
            self.range(rows, id);
        } else if m.command {
            if self.has(id) { self.ids.retain(|i| i != id) } else { self.ids.push(id.into()) }
            (self.from, self.at) = (Some(id.into()), Some(id.into()));
        } else {
            self.only(id);
        }
    }

    /// Goes some rows up or down. Gives the row it's at then.
    fn step(&mut self, rows: &[Id], by: isize, more: bool) -> Option<usize> {
        let now = self.at.as_ref().and_then(|a| rows.iter().position(|r| r == a));
        let to = match now {
            Some(i) => i.saturating_add_signed(by).min(rows.len().checked_sub(1)?),
            None if by < 0 || by == isize::MAX => rows.len().checked_sub(1)?,
            None => 0,
        };
        let id = rows.get(to)?.clone();
        if more { self.range(rows, &id) } else { self.only(&id) }
        Some(to)
    }
}

/// What a table remembers.
#[derive(Default)]
pub struct Table {
    pub sort: Sort,
    pub chosen: Chosen,
    /// How far down it is, and how much of it is seen.
    offset: f32,
    height: f32,
    /// The row that's to be in view next.
    pub jump: Option<usize>,
}

/// What was done with the keyboard, besides choosing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Pressed {
    Delete,
    Fold,
    Unfold,
}

impl Table {
    /// The arrow keys and the like, as long as nothing else needs them.
    pub(super) fn keys(&mut self, ui: &Ui, rows: &[Id]) -> Option<Pressed> {
        if ui.ctx().egui_wants_keyboard_input() || egui::Popup::is_any_open(ui.ctx()) || !ui.is_enabled() {
            return None;
        }
        let page = ((self.height / ROW) as isize - 1).max(1);
        let (m, pressed) = ui.input(|i| {
            let all = [Key::ArrowUp, Key::ArrowDown, Key::PageUp, Key::PageDown, Key::Home, Key::End, Key::A, Key::Delete, Key::ArrowLeft, Key::ArrowRight];
            (i.modifiers, all.into_iter().find(|k| i.key_pressed(*k)))
        });
        let by = match pressed? {
            Key::ArrowUp => -1,
            Key::ArrowDown => 1,
            Key::PageUp => -page,
            Key::PageDown => page,
            Key::Home => isize::MIN + 1,
            Key::End => isize::MAX,
            Key::A if m.command => {
                self.chosen.ids = rows.to_vec();
                return None;
            }
            Key::Delete if !self.chosen.ids.is_empty() => return Some(Pressed::Delete),
            Key::ArrowLeft => return Some(Pressed::Fold),
            Key::ArrowRight => return Some(Pressed::Unfold),
            _ => return None,
        };
        self.jump = self.chosen.step(rows, by, m.shift).or(self.jump);
        None
    }

    /// Shows the heads, and with `row` those rows that are in view. That gets the number of the row, what it's in and
    /// where its cells are. Those there's no room for are `Rect::NOTHING`.
    pub(super) fn show(&mut self, ui: &mut Ui, cols: &[Col], rows: usize, mut row: impl FnMut(&mut Ui, usize, Rect, &[Rect])) {
        let width = ui.available_width() - 10.0;
        // the last ones go first if there's no room, and the name never
        let least = |cols: &[Col]| cols.iter().map(|c| if c.width > 0.0 { c.width } else { 64.0 - c.width * 16.0 }).sum::<f32>();
        let mut there = cols.len();
        while there > 1 && least(&cols[..there]) > width {
            there -= 1;
        }
        let (all, cols) = (cols.len(), &cols[..there]);
        let fixed: f32 = cols.iter().map(|c| c.width.max(0.0)).sum();
        let shares: f32 = cols.iter().map(|c| (-c.width).max(0.0)).sum();
        let of = |c: &Col| if c.width > 0.0 { c.width } else { ((width - fixed) * -c.width / shares).max(40.0) };
        let cells = |r: Rect| {
            let mut x = r.left();
            let cell = |c: &Col| {
                let at = Rect::from_min_size(pos2(x + 6.0, r.top()), vec2(of(c) - 12.0, r.height()));
                x += of(c);
                at
            };
            let mut out: Vec<Rect> = cols.iter().map(cell).collect();
            out.resize(all, Rect::NOTHING);
            out
        };
        let (head, _) = ui.allocate_exact_size(vec2(width, 26.0), Sense::hover());
        let weak = ui.visuals().weak_text_color();
        for (c, r) in cols.iter().zip(cells(head)) {
            let on = c.sort == Some(self.sort.by);
            let ink = if on { ui.visuals().text_color() } else { weak };
            let w = cell(ui.painter(), r, c.name, ink, 12.0);
            let Some(by) = c.sort else { continue };
            let resp = ui.interact(r.expand2(vec2(5.0, 0.0)), ui.scope_id().with(("sort", c.name)), Sense::click());
            let label = fill("arch.sort_by", "Sort by {column}", &[("column", c.name)]);
            resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, &label));
            if on {
                let at = Rect::from_center_size(pos2(r.left() + w + 9.0, r.center().y), vec2(11.0, 11.0));
                icons::paint(ui.painter(), at, if self.sort.down { icons::DOWN } else { icons::UP }, ink, 1.3);
            }
            if resp.on_hover_text(label).clicked() {
                self.sort = self.sort.clicked(by);
            }
        }
        let line = Stroke::new(1.0, ui.visuals().widgets.noninteractive.bg_stroke.color);
        ui.painter().hline(head.x_range(), head.bottom(), line);
        ui.spacing_mut().item_spacing.y = 0.0;
        let mut area = ScrollArea::vertical().auto_shrink(false);
        if let Some(i) = self.jump.take() {
            let (top, bottom) = (i as f32 * ROW, (i + 1) as f32 * ROW);
            if top < self.offset || bottom > self.offset + self.height {
                let to = if top < self.offset { top - ROW } else { bottom + ROW - self.height };
                area = area.vertical_scroll_offset(to.max(0.0));
            }
        }
        let out = area.show_rows(ui, ROW, rows, |ui, seen| {
            for i in seen {
                let (_, r) = ui.allocate_space(vec2(width, ROW));
                row(ui, i, r, &cells(r));
            }
        });
        (self.offset, self.height) = (out.state.clamped_offset().y, out.inner_rect.height());
    }
}

pub(super) struct Col {
    pub name: &'static str,
    /// In points, or how large its share is of what's left if it's below zero.
    pub width: f32,
    pub sort: Option<Column>,
}

/// The ground of a row, which can be clicked.
pub(super) fn ground(ui: &Ui, r: Rect, id: &str, label: &str, on: bool) -> Response {
    let resp = ui.interact(r, ui.scope_id().with(("row", id)), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, label));
    let v = ui.visuals();
    if on || resp.hovered() || resp.has_focus() {
        let fill = if on { v.widgets.active.bg_fill } else { v.widgets.inactive.bg_fill };
        ui.painter().rect_filled(r.shrink2(vec2(0.0, 1.0)), 5.0, fill);
    }
    resp
}

/// As much of a text as fits, in one line. Gives its width.
pub(super) fn cell(p: &Painter, r: Rect, text: &str, ink: Color32, size: f32) -> f32 {
    if r.width() < 4.0 || text.is_empty() {
        return 0.0;
    }
    let mut job = egui::text::LayoutJob::simple_singleline(text.into(), FontId::proportional(size), ink);
    job.wrap = egui::text::TextWrapping::truncate_at_width(r.width());
    let g = p.layout_job(job);
    let size = g.size();
    p.galley(pos2(r.left(), r.center().y - size.y / 2.0), g, ink);
    size.x
}

/// A short text on a colour. Gives where it is, or nothing if there's no room for it.
pub(super) fn pill(p: &Painter, r: Rect, text: &str, fill: Color32, ink: Color32) -> Option<Rect> {
    let g = p.layout_no_wrap(text.into(), FontId::proportional(11.5), ink);
    let at = Rect::from_min_size(pos2(r.left(), r.center().y - 9.0), vec2(g.size().x + 12.0, 18.0));
    if !r.is_positive() || at.right() > r.right() {
        return None;
    }
    p.rect_filled(at, 5.0, fill);
    p.galley(pos2(at.left() + 6.0, at.center().y - g.size().y / 2.0), g, ink);
    Some(at)
}

/// A small arrow that folds what's below, with a place of its own to be clicked.
pub(super) fn arrow(ui: &Ui, at: Rect, id: &str, label: &str, open: bool) -> bool {
    let resp = ui.interact(at.expand(4.0), ui.scope_id().with(("fold", id)), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, open, label));
    let ink = if resp.hovered() { accent(ui.visuals().dark_mode) } else { ui.visuals().weak_text_color() };
    icons::paint(ui.painter(), at, if open { icons::DOWN } else { icons::CHEVRON }, ink, 1.4);
    resp.clicked()
}
