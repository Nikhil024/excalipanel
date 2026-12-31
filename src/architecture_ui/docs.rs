//! The window where the documentation of an object, a connection or a diagram is written, in Markdown, with what comes
//! of it beside. Nothing in it is ever run or loaded.

use super::connection_name;
use crate::app::App;
use crate::architecture::markdown::{self, Block, Mark, Span};
use crate::architecture::{Command, Id, Kind, MOST_IN_DOCUMENT, MOST_WRITTEN};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::ui::{accent, first_button, icon_button, with_keys};
use egui::{Color32, Context, FontFamily, FontId, Key, Modifiers, Rect, RichText, Sense, Stroke, TextFormat, Ui, UiBuilder, pos2, vec2};
use egui::text::{CCursor, CCursorRange, LayoutJob};

/// Which parts of the window there are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shows {
    Both,
    Text,
    Page,
}

pub struct Writing {
    project: u64,
    kind: Kind,
    id: Id,
    /// Which of its texts it is. One with a language of its own isn't Markdown.
    field: &'static str,
    pub text: String,
    /// What it was when it was opened or last kept. If that's what's here, nothing was typed.
    was: String,
    pub shows: Shows,
    fresh: bool,
    /// What was read of a text, to not read it anew all the time.
    read: Option<((String, u64), Vec<Block>)>,
    /// What came of a text with a language of its own.
    checked: Option<(String, String)>,
}

/// Which text of a record is written in the window.
fn text_field_of(kind: Kind) -> &'static str {
    if kind == Kind::Document { "text" } else { "description" }
}

/// How long such a text can be, in bytes.
fn most_of(kind: Kind, field: &str) -> usize {
    match (kind, field) {
        (Kind::Document, "text") => MOST_IN_DOCUMENT,
        (Kind::Contract, "text") | (Kind::Channel, "schema") => MOST_WRITTEN,
        _ => usize::MAX,
    }
}

const STRONG: &str = "M5.5 3 L5.5 17 M5.5 3 L10 3 C14.5 3 14.5 9.5 10 9.5 L5.5 9.5 M10 9.5 C15.5 9.5 15.5 17 10 17 L5.5 17";
const EMPHASIS: &str = "M8 3 L14.5 3 M5.5 17 L12 17 M11.3 3 L8.7 17";
const HEADING: &str = "M4.5 3 L4.5 17 M15.5 3 L15.5 17 M4.5 10 L15.5 10";
const LIST: &str = "F O3.5 5 1.2 1.2 O3.5 10 1.2 1.2 O3.5 15 1.2 1.2";
const LINES: &str = "M7.5 5 L17.5 5 M7.5 10 L17.5 10 M7.5 15 L17.5 15";
const NUMBERS: &str = "M3 3.5 L4.2 2.8 L4.2 7 M2.5 13.2 C3 11.8 5.4 12 5 13.8 L2.7 16.8 L5.4 16.8 M8.5 5 L17.5 5 M8.5 10 L17.5 10 M8.5 15 L17.5 15";
const QUOTE: &str = "M4 4 L4 16 M8 5.5 L17 5.5 M8 10 L17 10 M8 14.5 L13.5 14.5";

fn text_id() -> egui::Id {
    egui::Id::unique("documentation text")
}

impl App {
    /// Opens the window for a text. In view mode it can only be read.
    pub fn write_about(&mut self, kind: Kind, id: &str) {
        self.write_field(kind, id, text_field_of(kind));
    }

    /// The same for the text of a contract or the schema of a channel.
    pub(super) fn write_field(&mut self, kind: Kind, id: &str, field: &'static str) {
        self.settle();
        let Some(project) = self.arch.as_ref().map(|v| v.project) else { return };
        let Some(text) = self.description_of(kind, id, field) else { return };
        let shows = if self.view { Shows::Page } else { Shows::Both };
        self.architecture.writing = Some(Writing { project, kind, id: id.into(), field, was: text.clone(), text, shows, fresh: true, read: None, checked: None });
    }

    /// About the selected object or connection, or the diagram if there's none.
    pub fn write_about_selected(&mut self) {
        use crate::architecture::view::Part;
        self.settle();
        let of = match self.selected_part() {
            Some(Part::Node { object, .. }) => Some((Kind::Object, object)),
            Some(Part::Edge { connection, .. }) => Some((Kind::Connection, connection)),
            _ => self.diagram().map(|d| (Kind::Diagram, d.id.clone())),
        };
        if let Some((kind, id)) = of {
            self.write_about(kind, &id);
        }
    }

    fn description_of(&self, kind: Kind, id: &str, field: &str) -> Option<String> {
        let m = self.session()?.model();
        match kind {
            Kind::Contract => m.contracts.get(id).map(|c| if field == "text" { c.text.clone() } else { c.description.clone() }),
            Kind::Channel => m.channels.get(id).map(|c| if field == "schema" { c.schema.clone() } else { c.description.clone() }),
            Kind::Document => m.documents.get(id).map(|d| d.text.clone()),
            Kind::Object => m.objects.get(id).map(|o| o.description.clone()),
            Kind::Connection => m.connections.get(id).map(|c| c.description.clone()),
            Kind::Diagram => m.diagrams.get(id).map(|d| d.description.clone()),
            _ => None,
        }
    }

    /// Keeps what's typed so far, letter by letter as it is. The window stays.
    pub(crate) fn finish_writing(&mut self) {
        // while it's taken out, nothing else tries to keep it
        let Some(mut w) = self.architecture.writing.take() else { return };
        let here = self.arch.as_ref().is_some_and(|v| v.project == w.project);
        // if nothing was typed, what's there now is from somebody else
        if here && !self.view && w.text != w.was && self.description_of(w.kind, &w.id, w.field).is_some_and(|d| d != w.text) {
            let name = self.session().map(|s| if w.kind == Kind::Connection { connection_name(s.model(), &w.id) } else { s.model().name_of(w.kind, &w.id) }).unwrap_or_default();
            let f = super::fields(serde_json::json!({ w.field: w.text }));
            if self.carry_out(&if w.field == "description" { format!("Document {name}") } else { format!("Edit {name}") }, vec![Command::Patch { kind: w.kind, id: w.id.clone(), fields: f }]) {
                w.was = w.text.clone();
            }
        }
        self.architecture.writing = Some(w);
    }

    /// If somebody else changed the text while the window is open: theirs is taken in as long as nothing was typed here, and else that's said, as
    /// what's typed here takes its place.
    fn take_others_text(&mut self, w: &mut Writing) {
        let Some(now) = self.description_of(w.kind, &w.id, w.field).filter(|n| *n != w.was) else { return };
        if w.text == w.was {
            w.text = now.clone();
        } else if w.text != now {
            self.tell(t("arch.others_wrote", "Somebody else changed this text as well. Yours will take its place, and theirs stays in the history"));
        }
        w.was = now;
    }

    /// A button that opens the window.
    pub(super) fn write_button(&mut self, ui: &mut Ui, kind: Kind, id: &str) {
        let label = if self.view { t("arch.read_documentation", "Read documentation") } else { t("arch.write_documentation", "Write in a window…") };
        if ui.add(egui::Button::new(RichText::new(label).size(13.0)).min_size(vec2(ui.available_width(), 24.0))).clicked() {
            self.write_about(kind, id);
        }
    }

    pub(super) fn show_writing(&mut self, ctx: &Context) {
        let front = self.arch.as_ref().map(|v| v.project);
        let there = self.architecture.writing.as_ref().is_some_and(|w| Some(w.project) == front && self.description_of(w.kind, &w.id, w.field).is_some());
        if !there {
            self.architecture.writing = None;
            return;
        }
        let Some(mut w) = self.architecture.writing.take() else { return };
        self.take_others_text(&mut w);
        let screen = ctx.content_rect().size();
        let size = vec2((screen.x - 80.0).min(1040.0), (screen.y - 90.0).min(680.0));
        let frame = egui::Frame::window(&ctx.global_style()).inner_margin(16);
        let (mut close, mut copy) = (false, false);
        let mut open = None;
        let source = w.is_source();
        let place = (self.page(), self.diagram().map(|d| d.id.clone()));
        if !self.view && w.kind == Kind::Document {
            self.attach_what_comes(ctx, &mut w);
        }
        let modal = egui::Modal::new(egui::Id::unique("documentation")).frame(frame).show(ctx, |ui| {
            ui.set_min_size(size);
            ui.set_max_size(size);
            let name = self.session().map(|s| if w.kind == Kind::Connection { connection_name(s.model(), &w.id) } else { s.model().name_of(w.kind, &w.id) }).unwrap_or_default();
            ui.horizontal(|ui| {
                ui.set_width(size.x);
                ui.add(egui::Label::new(RichText::new(visual(&name)).size(18.0)).truncate());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if first_button(ui, if self.view { t("buttons.close", "Close") } else { t("arch.done", "Done") }, vec2(76.0, 28.0)).clicked() {
                        close = true;
                    }
                    let about = t("arch.copy_about", "Copy as Markdown, without links to files on this computer");
                    if icon_button(ui, icons::COPY, about, false, true, 28.0, "").clicked() {
                        copy = true;
                    }
                });
            });
            if !self.view && !source {
                ui.add_space(4.0);
                w.tools(ui);
                if w.kind == Kind::Document {
                    self.attach_line(ui, &w.id);
                }
            }
            ui.add_space(6.0);
            let all = ui.available_rect_before_wrap();
            let half = all.width() / 2.0;
            let (left, right) = match w.shows {
                Shows::Both => (Some(all.with_max_x(all.left() + half - 10.0)), Some(all.with_min_x(all.left() + half + 10.0))),
                Shows::Text => (Some(all), None),
                Shows::Page => (None, Some(all)),
            };
            if let Some(r) = left {
                ui.scope_builder(UiBuilder::new().max_rect(r).id_salt("text"), |ui| self.edit_text(ui, &mut w));
            }
            if let Some(r) = right {
                ui.scope_builder(UiBuilder::new().max_rect(r).id_salt("page"), |ui| {
                    egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                        ui.set_width(r.width() - 12.0);
                        open = if source { self.source_told(ui, &mut w); None } else { self.page_of(ui, &mut w) };
                        // a diagram has no other place at which it's told what's about it
                        if w.kind == Kind::Diagram {
                            ui.add_space(10.0);
                            ui.separator();
                            self.decisions_about(ui, w.kind, &w.id);
                            self.written_about(ui, w.kind, &w.id);
                        }
                    });
                });
                if left.is_some() {
                    ui.painter().vline(all.center().x, all.y_range(), ui.visuals().widgets.noninteractive.bg_stroke);
                }
            }
        });
        // another window may be above it
        close |= self.dialog.is_none() && self.files.is_none() && !self.is_asking() && modal.should_close();
        close |= !self.view && self.dialog.is_none() && ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Enter));
        // something else was chosen in it
        close |= place != (self.page(), self.diagram().map(|d| d.id.clone()));
        let (kind, id) = (w.kind, w.id.clone());
        self.architecture.writing = Some(w);
        if copy {
            self.finish_writing();
            if let Some(s) = self.session() {
                ctx.copy_text(if source { self.architecture.writing.as_ref().map(|w| w.text.clone()).unwrap_or_default() } else { markdown::about(s.model(), kind, &id) });
            }
            self.tell(t("arch.copied", "Copied"));
        }
        if close {
            self.finish_writing();
            // what's too long to be kept stays, to be made shorter
            if self.view || self.architecture.writing.as_ref().is_none_or(|w| w.text.len() <= most_of(w.kind, w.field)) {
                self.architecture.writing = None;
            }
        }
        if let Some(link) = open {
            self.follow_link(&link);
        }
    }

    fn edit_text(&mut self, ui: &mut Ui, w: &mut Writing) {
        let height = ui.available_height();
        let (source, fresh, id) = (w.is_source(), std::mem::take(&mut w.fresh), w.id.clone());
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            let width = ui.available_width() - 12.0;
            let font = if source { FontId::new(12.5, code_font()) } else { FontId::proportional(14.0) };
            let hint = if source { t("arch.paste_here", "Paste it here") } else { t("arch.write_here", "What is it for? Who runs it? What does it need?") };
            /// The field is for as long as its text is there.
            fn of_text<F: for<'a> FnOnce(&'a mut String) -> egui::TextEdit<'a>>(f: F) -> F {
                f
            }
            let make = of_text(move |text| {
                egui::TextEdit::multiline(text).desired_width(width).min_size(vec2(0.0, height - 8.0)).font(font).margin(egui::Margin::same(10)).hint_text(hint)
            });
            let edit = if source { let e = make(&mut w.text).id(text_id()).code_editor(); ui.add(e) } else { self.naming_field(ui, text_id(), &mut w.text, &id, make).0 };
            edit.widget_info(|| {
                let mut i = egui::WidgetInfo::text_edit(true, &w.text, &w.text, "");
                i.label = Some(if source { t("arch.contract_text", "Text of it") } else { t("arch.documentation_text", "Documentation") }.into());
                i
            });
            if fresh {
                edit.request_focus();
            }
        });
    }

    fn page_of(&mut self, ui: &mut Ui, w: &mut Writing) -> Option<String> {
        // names can be others once the model is
        let of = (w.text.clone(), self.session().map_or(0, |s| s.state()));
        if w.read.as_ref().is_none_or(|r| r.0 != of) {
            w.read = Some((of, self.read_text(&w.text)));
        }
        let blocks = &w.read.as_ref().expect("just read").1;
        if blocks.is_empty() {
            ui.label(RichText::new(t("arch.nothing_written", "Nothing is written yet")).weak());
        }
        let with = self.attached_to(ui.ctx(), if w.kind == Kind::Document { &w.id } else { "" });
        show_page(ui, blocks, &with)
    }

    /// Whether what's written so far can be read, or why not.
    fn source_told(&self, ui: &mut Ui, w: &mut Writing) {
        if w.checked.as_ref().is_none_or(|c| c.0 != w.text) {
            let told = self.session().and_then(|s| {
                let m = s.model();
                Some(match w.kind {
                    Kind::Contract => super::contracts::told(&crate::architecture::contracts::read(m.contracts.get(&w.id)?.kind, &w.text)),
                    _ => super::contracts::told(&crate::architecture::contracts::message(m.channels.get(&w.id)?.format, &w.text)),
                })
            });
            w.checked = Some((w.text.clone(), if w.text.trim().is_empty() { String::new() } else { told.unwrap_or_default() }));
        }
        let told = &w.checked.as_ref().expect("just looked at").1;
        ui.label(RichText::new(if told.is_empty() { t("arch.nothing_written", "Nothing is written yet") } else { told }).size(13.5));
    }
}

impl Writing {
    /// Marks what's selected in the text.
    fn mark(&mut self, ctx: &Context, m: Mark) {
        let mut state = egui::text_edit::TextEditState::load(ctx, text_id()).unwrap_or_default();
        let end = self.text.chars().count();
        let at = state.cursor.char_range().map_or(end..end, |r| {
            let r = r.as_sorted_char_range();
            usize::from(r.start)..usize::from(r.end)
        });
        let (text, at) = markdown::mark(&self.text, at, m);
        self.text = text;
        state.cursor.set_char_range(Some(CCursorRange::two(CCursor::new(at.start), CCursor::new(at.end))));
        state.store(ctx, text_id());
        ctx.memory_mut(|m| m.request_focus(text_id()));
    }

    fn tools(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let cmd = Modifiers::COMMAND;
        let all = [
            (Mark::Strong, STRONG, t("arch.strong", "Bold"), Some(Key::B)),
            (Mark::Emphasis, EMPHASIS, t("arch.emphasis", "Italic"), Some(Key::I)),
            (Mark::Code, icons::EMBED, t("arch.code", "Code"), Some(Key::E)),
            (Mark::Link, icons::LINK, t("arch.link", "Link"), Some(Key::K)),
            (Mark::Heading, HEADING, t("arch.heading", "Heading"), None),
            (Mark::List, LINES, t("arch.list", "List"), None),
            (Mark::Numbers, NUMBERS, t("arch.numbered_list", "Numbered list"), None),
            (Mark::Quote, QUOTE, t("arch.quote", "Quote"), None),
        ];
        let turn = ctx.input_mut(|i| i.consume_key(cmd, Key::M));
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            let writes = self.shows != Shows::Page;
            for (m, icon, name, key) in all {
                let keys = key.map(|k| format!("Ctrl+{}", k.name())).unwrap_or_default();
                let b = icon_button(ui, icon, &with_keys(name, &keys), false, writes, 28.0, "");
                if m == Mark::List {
                    icons::paint(ui.painter(), Rect::from_center_size(b.rect.center(), b.rect.size() * 0.55), LIST, ui.visuals().text_color().gamma_multiply(if writes { 1.0 } else { 0.3 }), 1.3);
                }
                if writes && (b.clicked() || key.is_some_and(|k| ctx.input_mut(|i| i.consume_key(cmd, k)))) {
                    self.mark(&ctx, m);
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let all = [
                    (Shows::Page, icons::EYE, t("arch.show_page", "Only the page")),
                    (Shows::Both, "M2.5 4 L17.5 4 L17.5 16 L2.5 16 Z M10 4 L10 16", t("arch.show_both", "Text and page")),
                    (Shows::Text, icons::PENCIL, t("arch.show_text", "Only the text")),
                ];
                for (s, icon, name) in all {
                    if icon_button(ui, icon, &with_keys(name, "Ctrl+M"), self.shows == s, true, 28.0, "").clicked() {
                        self.shows = s;
                    }
                }
            });
        });
        if turn {
            self.shows = match self.shows {
                Shows::Both => Shows::Page,
                Shows::Page => Shows::Text,
                Shows::Text => Shows::Both,
            };
            self.fresh = true;
        }
    }

    /// Whether it's in a language of its own, and nothing for people to read as it is.
    fn is_source(&self) -> bool {
        matches!((self.kind, self.field), (Kind::Contract, "text") | (Kind::Channel, "schema"))
    }

    /// Puts something where the cursor is.
    pub(super) fn insert(&mut self, ctx: &Context, new: &str) {
        let mut state = egui::text_edit::TextEditState::load(ctx, text_id()).unwrap_or_default();
        let end = self.text.chars().count();
        let at = state.cursor.char_range().map_or(end, |r| usize::from(r.primary.index)).min(end);
        let byte = self.text.char_indices().nth(at).map_or(self.text.len(), |c| c.0);
        // not grown together with the word before it
        let gap = self.text[..byte].chars().next_back().is_some_and(|c| !c.is_whitespace() && c != '(');
        let new = if gap { format!(" {new}") } else { new.to_string() };
        self.text.insert_str(byte, &new);
        state.cursor.set_char_range(Some(CCursorRange::one(CCursor::new(at + new.chars().count()))));
        state.store(ctx, text_id());
        ctx.memory_mut(|m| m.request_focus(text_id()));
    }

    pub(super) fn document(&self) -> &Id {
        &self.id
    }
}

// ------------------------------------------------------------------ the page

fn is_rtl(c: char) -> bool {
    matches!(c, '\u{590}'..='\u{8ff}' | '\u{fb1d}'..='\u{fdff}' | '\u{fe70}'..='\u{feff}')
}

/// What a text can show that isn't in it: files that are attached, with their names and sizes, and pictures of those that have one.
#[derive(Default)]
pub(super) struct With {
    pub files: std::collections::HashMap<Id, (String, String, Option<egui::TextureHandle>)>,
}

/// Shows a text that was read. Gives the link that was clicked, as it's written.
pub(super) fn show_blocks(ui: &mut Ui, blocks: &[Block]) -> Option<String> {
    show_page(ui, blocks, &With::default())
}

/// A paragraph, with each file that's named in it on a line of its own.
fn paragraph(ui: &mut Ui, spans: &[Span], with: &With) -> Option<String> {
    let file = |s: &Span| s.link.as_deref().and_then(crate::architecture::mentions::attached).map(String::from);
    if !spans.iter().any(|s| file(s).is_some()) {
        return line(ui, spans, 14.0, false);
    }
    let mut open = None;
    for (i, part) in spans.chunk_by(|a, b| file(a) == file(b)).enumerate() {
        ui.push_id(i, |ui| {
            let Some(id) = file(&part[0]) else {
                if part.iter().any(|s| !s.text.trim().is_empty()) {
                    open = line(ui, part, 14.0, false).or(open.take());
                }
                return;
            };
            let label: String = part.iter().map(|s| s.text.as_str()).collect();
            match with.files.get(&id) {
                Some((name, _, Some(picture))) => {
                    let size = picture.resolution_vec2();
                    let k = (ui.available_width() / size.x).min(560.0 / size.y).min(1.0);
                    let resp = ui.add(egui::Image::new((picture.id(), size * k)).corner_radius(4).sense(Sense::click()));
                    let about = if label.trim().is_empty() || label == "image" { name.clone() } else { label.clone() };
                    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, &about));
                    if resp.on_hover_text(fill("arch.save_named", "Save {name}…", &[("name", name)])).clicked() {
                        open = Some(part[0].link.clone().unwrap_or_default());
                    }
                }
                Some((name, size, None)) => {
                    if super::documents::file_row(ui, name, size, 420.0) {
                        open = Some(part[0].link.clone().unwrap_or_default());
                    }
                }
                None => {
                    ui.label(RichText::new(format!("{label} ({})", t("arch.is_gone", "gone"))).strikethrough().weak());
                }
            }
        });
    }
    open
}

/// The same with what's attached.
pub(super) fn show_page(ui: &mut Ui, blocks: &[Block], with: &With) -> Option<String> {
    let mut open = None;
    ui.spacing_mut().item_spacing.y = 8.0;
    for (i, b) in blocks.iter().enumerate() {
        ui.push_id(i, |ui| {
            let clicked = match b {
                Block::Heading(n, s) => {
                    if i > 0 {
                        ui.add_space(6.0);
                    }
                    line(ui, s, [23.0, 19.0, 16.5, 15.0, 14.0, 13.0][n.clamp(&1, &6) - 1], true)
                }
                Block::Paragraph(s) => paragraph(ui, s, with),
                Block::Quote(b) => {
                    let inner = egui::Frame::new().inner_margin(egui::Margin { left: 14, ..Default::default() }).show(ui, |ui| {
                        let faint = ui.visuals().text_color().gamma_multiply(0.75);
                        ui.visuals_mut().override_text_color = Some(faint);
                        ui.set_width(ui.available_width());
                        show_page(ui, b, with)
                    });
                    let r = inner.response.rect;
                    ui.painter().rect_filled(r.with_max_x(r.left() + 3.0), 1.5, accent(ui.visuals().dark_mode).gamma_multiply(0.6));
                    inner.inner
                }
                Block::List(first, items) => {
                    let mut open = None;
                    ui.spacing_mut().item_spacing.y = 4.0;
                    for (i, item) in items.iter().enumerate() {
                        ui.push_id(i, |ui| {
                            let all = ui.available_rect_before_wrap();
                            let ink = ui.visuals().text_color();
                            match first {
                                Some(n) => {
                                    let g = ui.painter().layout_no_wrap(format!("{}.", n.saturating_add(i as u32)), FontId::proportional(14.0), ink);
                                    ui.painter().galley(pos2(all.left() + 20.0 - g.size().x, all.top()), g, ink);
                                }
                                None => {
                                    ui.painter().circle_filled(pos2(all.left() + 13.0, all.top() + 10.0), 2.3, ink);
                                }
                            }
                            let inner = ui.scope_builder(UiBuilder::new().max_rect(all.with_min_x(all.left() + 26.0)), |ui| show_page(ui, item, with));
                            open = inner.inner.or(open.take());
                        });
                    }
                    open
                }
                Block::Code(s) => {
                    let ground = ui.visuals().widgets.inactive.bg_fill;
                    egui::Frame::new().fill(ground).corner_radius(6).inner_margin(10).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        egui::ScrollArea::horizontal().show(ui, |ui| {
                            let s = RichText::new(s).font(FontId::new(13.0, code_font()));
                            ui.add(egui::Label::new(s).extend());
                        });
                    });
                    None
                }
                Block::Rule => {
                    ui.separator();
                    None
                }
            };
            open = clicked.or(open.take());
        });
    }
    open
}

fn code_font() -> FontFamily {
    FontFamily::Name("8".into())
}

fn format(ui: &Ui, s: &Span, size: f32, heading: bool) -> TextFormat {
    let v = ui.visuals();
    let ink = if s.link.is_some() { accent(v.dark_mode) } else if s.strong || heading { v.strong_text_color() } else { v.text_color() };
    let mut f = TextFormat::simple(if s.code { FontId::new(size * 0.93, code_font()) } else { FontId::proportional(size) }, ink);
    f.italics = s.emphasis;
    if s.code {
        f.background = v.widgets.inactive.bg_fill;
    }
    if s.struck {
        f.strikethrough = Stroke::new(1.0, ink);
    }
    if s.link.is_some() {
        f.underline = Stroke::new(1.0, ink.gamma_multiply(0.6));
    }
    f
}

/// A paragraph. What runs from right to left is broken into lines here, as egui would put them in the wrong order.
fn line(ui: &mut Ui, spans: &[Span], size: f32, heading: bool) -> Option<String> {
    let width = ui.available_width();
    if !spans.iter().any(|s| s.text.chars().any(is_rtl)) {
        let pieces: Vec<(String, &Span)> = spans.iter().map(|s| (s.text.clone(), s)).collect();
        return flow(ui, &pieces, size, heading, width, false, 0);
    }
    // words, each with the pieces of it that look different
    let mut lines: Vec<Vec<Vec<(String, &Span)>>> = vec![vec![]];
    let mut open = false;
    for s in spans {
        for (i, part) in s.text.split([' ', '\n']).enumerate() {
            if i > 0 {
                open = false;
            }
            if !part.is_empty() {
                let l = lines.last_mut().expect("never empty");
                match l.last_mut().filter(|_| open) {
                    Some(w) => w.push((part.into(), s)),
                    None => l.push(vec![(part.into(), s)]),
                }
                open = true;
            }
        }
    }
    let measure = |w: &[(String, &Span)]| -> f32 {
        let mut job = LayoutJob::default();
        w.iter().for_each(|(t, s)| job.append(t, 0.0, format(ui, s, size, heading)));
        ui.painter().layout_job(job).size().x
    };
    let space = size * 0.27;
    let mut broken: Vec<Vec<Vec<(String, &Span)>>> = vec![];
    for l in lines {
        let (mut now, mut x) = (vec![], 0.0);
        for w in l {
            let wide = measure(&w);
            if x + wide > width && !now.is_empty() {
                broken.push(std::mem::take(&mut now));
                x = 0.0;
            }
            x += wide + space;
            now.push(w);
        }
        broken.push(now);
    }
    let mut clicked = None;
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        for (n, mut l) in broken.into_iter().enumerate() {
            let rtl = |w: &[(String, &Span)]| w.iter().any(|p| p.0.chars().any(is_rtl));
            // the words are seen from the right, but those of other languages keep their order
            l.reverse();
            let mut i = 0;
            while i < l.len() {
                let end = l[i..].iter().position(|w| rtl(w)).map_or(l.len(), |n| i + n);
                l[i..end].reverse();
                i = end + 1;
            }
            let mut pieces: Vec<(String, &Span)> = vec![];
            for mut w in l {
                if rtl(&w) {
                    w.reverse();
                }
                if let Some(last) = pieces.last_mut() {
                    last.0.push(' ');
                }
                pieces.extend(w.into_iter().map(|(t, s)| (visual(&t), s)));
            }
            clicked = flow(ui, &pieces, size, heading, width, true, n).or(clicked.take());
        }
    });
    clicked
}

/// Puts pieces of text one after the other. Those with a link can be clicked.
fn flow(ui: &mut Ui, pieces: &[(String, &Span)], size: f32, heading: bool, width: f32, right: bool, salt: usize) -> Option<String> {
    let job = |ui: &Ui, only_strong: bool| {
        let mut job = LayoutJob::default();
        job.wrap.max_width = if right { f32::INFINITY } else { width };
        for (t, s) in pieces {
            let mut f = format(ui, s, size, heading);
            if only_strong {
                (f.background, f.underline, f.strikethrough) = (Color32::TRANSPARENT, Stroke::NONE, Stroke::NONE);
                if !(s.strong || heading) {
                    f.color = Color32::TRANSPARENT;
                }
            }
            job.append(t, 0.0, f);
        }
        job
    };
    let g = ui.painter().layout_job(job(ui, false));
    let (r, resp) = ui.allocate_exact_size(vec2(width, g.size().y), Sense::hover());
    // it's painted, so whoever has it read out is told what it says
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, g.text().trim()));
    let at = if right { pos2(r.right() - g.size().x, r.top()) } else { r.min };
    let ink = ui.visuals().text_color();
    ui.painter().galley(at, g.clone(), ink);
    if heading || pieces.iter().any(|p| p.1.strong) {
        // the fonts have no bold letters, so these are painted twice
        let twice = ui.painter().layout_job(job(ui, true));
        ui.painter().galley(at + vec2(0.55, 0.0), twice, ink);
    }
    if pieces.iter().all(|p| p.1.link.is_none()) {
        return None;
    }
    let mut open = None;
    let mut start = 0;
    let mut n = 0;
    let mut i = 0;
    while i < pieces.len() {
        // one link can have several looks
        let link = &pieces[i].1.link;
        let mut text = String::new();
        let from = start;
        while i < pieces.len() && pieces[i].1.link == *link {
            text += &pieces[i].0;
            start += pieces[i].0.chars().count();
            i += 1;
        }
        let Some(address) = link else { continue };
        let mut c = 0;
        for row in &g.rows {
            let (a, b) = (from.max(c), start.min(c + row.glyphs.len()));
            if a < b {
                let (first, last) = (&row.glyphs[a - c], &row.glyphs[b - c - 1]);
                let x = at.x + row.pos.x;
                let spot = Rect::from_min_max(pos2(x + first.pos.x, at.y + row.min_y()), pos2(x + last.max_x(), at.y + row.max_y()));
                let resp = ui.interact(spot, ui.scope_id().with(("link", salt, n)), Sense::click());
                n += 1;
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, text.trim()));
                let about = match crate::architecture::mentions::read(address) {
                    Some((k, _)) => fill("arch.go_to_kind", "Go to it: {kind}", &[("kind", super::history::kind_word(k))]),
                    None => fill("arch.leads_to_address", "Leads to {address}", &[("address", address)]),
                };
                if resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(about).clicked() {
                    open = Some(address.clone());
                }
            }
            c += row.glyphs.len() + usize::from(row.ends_with_newline);
        }
    }
    open
}
