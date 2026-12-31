//! The page that reads a model from a text or a file. All that it'd do is shown first.

use super::inspector::pick;
use super::{App, Page};
use crate::app::Ask;
use crate::architecture::{Action, Import, Kind, Known, Model, read_import};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::model::{new_id, now_ms};
use crate::ui::{bad, first_button};
use egui::{Context, FontId, RichText, Sense, Ui, vec2};
use std::path::Path;

/// A small model that has one of everything.
pub const SAMPLE: &str = include_str!("../../assets/architecture/sample.yaml");
/// What can be in a file, as a JSON Schema.
pub const SCHEMA: &str = include_str!("../../docs/architecture/exchange-2.json");

#[derive(Default)]
pub struct Importing {
    pub text: String,
    /// The file it's from.
    pub file: String,
    pub known: Known,
    /// What came of it, for this text, choice and state of the project.
    looked: Option<((String, Known, u64), Import)>,
    /// The line to go to.
    line: Option<usize>,
}

impl Importing {
    pub fn found(&self) -> Option<&Import> {
        self.looked.as_ref().map(|l| &l.1)
    }
}

/// Whether there's so little yet that somebody may want to begin with what's written down elsewhere.
fn is_small(m: &Model) -> bool {
    let objects = m.objects.values().filter(|o| o.kind != crate::architecture::ObjectKind::Root).count();
    objects < 20 && m.connections.len() < 10 && m.diagrams.len() < 3
}

impl App {
    /// Offers to import on the first page, while there's little in the landscape. It's for each landscape until somebody closes it.
    pub(super) fn offer_import(&mut self, ui: &mut Ui) {
        let Some((m, id)) = self.session().map(|s| (s.model().clone(), s.project().id.clone())) else { return };
        if self.view || !self.may("replace") || !is_small(&m) || self.usage().no_import_offer {
            return;
        }
        let v = ui.visuals().clone();
        egui::Frame::new().fill(v.widgets.inactive.bg_fill).corner_radius(8).inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.set_width(ui.available_width());
                let (r, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
                icons::paint(ui.painter(), r, Page::Import.icon(), v.text_color(), 1.4);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if crate::ui::icon_button(ui, icons::CLOSE, t("arch.no_import_offer", "Don't offer it here again"), false, true, 26.0, "").clicked() {
                        self.with_usage_of(id, |u| u.no_import_offer = true);
                    }
                    if ui.button(t("arch.import_model", "Import a model…")).clicked() {
                        self.ask_import();
                    }
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        let about = t("arch.import_offer", "Is it written down somewhere already? YAML, JSON and Mermaid can be imported, also what an AI made of your code.");
                        ui.add(egui::Label::new(RichText::new(about).size(13.0)).wrap());
                    });
                });
            });
        });
        ui.add_space(8.0);
    }

    /// The same at a table.
    pub(super) fn import_button(&mut self, ui: &mut Ui) {
        if !self.view && self.may("replace") && ui.add(egui::Button::new(t("arch.import_short", "Import…")).min_size(vec2(76.0, 28.0))).clicked() {
            self.ask_import();
        }
    }

    /// Opens the page to import something into the project in front.
    pub fn ask_import(&mut self) {
        if !self.may("replace") {
            return self.tell_no_right();
        }
        self.turn_to(Page::Import);
    }

    /// The same with a file. Without a project it's for a new one.
    pub fn import_file(&mut self, ctx: &Context, path: &Path) {
        match crate::app::read_text(path) {
            Ok(text) => {
                if self.arch.is_none() {
                    let name = path.file_stem().unwrap_or_default().to_string_lossy();
                    let domain = t("arch.default_domain", "Main");
                    self.new_project(&name, domain, t("arch.context", "Context"));
                }
                let i = &mut self.architecture.importing;
                (i.text, i.file, i.looked, i.line) = (text, crate::app::file_name(path), None, None);
                self.ask_import();
            }
            Err(e) => self.say(ctx, crate::app::cant_open(&crate::app::file_name(path), &e.to_string())),
        }
    }

    pub(super) fn import_page(&mut self, ui: &mut Ui) {
        let mut choose = false;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            choose = ui.button(t("arch.choose_file", "Choose a file…")).clicked();
            if ui.button(t("arch.use_sample", "Show a sample")).clicked() {
                let i = &mut self.architecture.importing;
                (i.text, i.file) = (SAMPLE.into(), String::new());
            }
            if ui.button(t("arch.copy_schema", "Copy the schema")).clicked() {
                ui.ctx().copy_text(SCHEMA.into());
                self.tell(t("arch.schema_copied", "The JSON Schema is on the clipboard"));
            }
            ui.scope(|ui| {
                ui.set_max_width(260.0);
                let all = [
                    (Known::Update, t("arch.known_update", "Update what's here already").to_string()),
                    (Known::Keep, t("arch.known_keep", "Leave what's here as it is").into()),
                ];
                let i = &mut self.architecture.importing;
                if let Some(k) = pick(ui, "known", t("arch.known", "What's here already"), &i.known.clone(), &all) {
                    i.known = k;
                }
            });
        });
        if choose {
            self.ask = Some(Ask::ImportModel);
        }
        let about = "YAML, JSON or C4 diagrams of Mermaid, up to 8 MB. Each object needs an id, a name and a type, and says by id what it's in. The ids are kept, so the same file can be imported again.";
        ui.label(RichText::new(t("arch.import_about", about)).size(12.0).weak());
        ui.add_space(6.0);
        let Some(state) = self.session().map(|s| s.state()) else { return };
        let i = &self.architecture.importing;
        let key = (i.text.clone(), i.known, state);
        if i.looked.as_ref().is_none_or(|l| l.0 != key) && !ui.input(|i| i.pointer.any_down()) {
            let s = self.session().expect("seen above");
            let found = read_import(s.model(), &s.project().id, &key.0, key.1, &mut new_id, now_ms());
            self.architecture.importing.looked = Some((key, found));
        }
        let whole = ui.available_rect_before_wrap();
        let half = (whole.width() - 16.0) / 2.0;
        let mut left = ui.new_child(egui::UiBuilder::new().max_rect(egui::Rect::from_min_size(whole.min, vec2(half, whole.height()))).id_salt("text"));
        self.import_text(&mut left);
        let at = whole.min + vec2(half + 16.0, 0.0);
        let mut right = ui.new_child(egui::UiBuilder::new().max_rect(egui::Rect::from_min_size(at, vec2(half, whole.height()))).id_salt("found"));
        self.import_findings(&mut right);
    }

    fn import_text(&mut self, ui: &mut Ui) {
        let i = &mut self.architecture.importing;
        if !i.file.is_empty() {
            ui.label(RichText::new(visual(&i.file)).strong());
        }
        let line = i.line.take();
        let row = ui.fonts_mut(|f| f.row_height(&FontId::monospace(12.0)));
        let mut area = egui::ScrollArea::both().auto_shrink(false).id_salt("import text");
        if let Some(l) = line {
            area = area.vertical_scroll_offset(((l as f32 - 6.0) * row).max(0.0));
        }
        area.show(ui, |ui| {
            let edit = egui::TextEdit::multiline(&mut i.text).font(FontId::monospace(12.0)).desired_width(f32::INFINITY).desired_rows(30).code_editor();
            let edit = edit.hint_text(t("arch.paste_here", "Paste a model here, or choose a file")).id(egui::Id::unique("import text"));
            let e = ui.add(edit);
            e.widget_info(|| egui::WidgetInfo::labeled(egui::Role::MultilineTextInput, true, t("arch.model_text", "Model as text")));
            if let Some(l) = line {
                // the whole line is selected
                let start: usize = i.text.split_inclusive('\n').take(l.saturating_sub(1)).map(|s| s.chars().count()).sum();
                let end = start + i.text.lines().nth(l.saturating_sub(1)).map_or(0, |s| s.chars().count());
                let mut state = egui::text_edit::TextEditState::load(ui.ctx(), e.id).unwrap_or_default();
                let c = egui::text::CCursor::new;
                state.cursor.set_char_range(Some(egui::text::CCursorRange::two(c(start), c(end))));
                state.store(ui.ctx(), e.id);
                e.request_focus();
            }
        });
    }

    fn import_findings(&mut self, ui: &mut Ui) {
        if self.architecture.importing.text.trim().is_empty() {
            ui.label(RichText::new(t("arch.import_nothing", "What's in it will be shown here, before anything is done.")).weak());
            return;
        }
        let Some(found) = self.architecture.importing.found().cloned() else { return };
        let count = |a: Action| found.rows.iter().filter(|r| r.action == a).count().to_string();
        let mut go = false;
        ui.horizontal(|ui| {
            let ready = found.issues.is_empty() && !found.is_empty();
            go = ui.add_enabled_ui(ready, |ui| first_button(ui, t("arch.import_now", "Import"), vec2(90.0, 28.0)).clicked()).inner;
            let values = [("new", &*count(Action::New)), ("changed", &*count(Action::Update)), ("same", &*count(Action::Keep))];
            ui.label(fill("arch.import_counts", "New: {new}   Changed: {changed}   As it was: {same}", &values));
        });
        if found.issues.is_empty() && found.is_empty() {
            ui.label(RichText::new(t("arch.nothing_new", "All of it is here already.")).weak());
        }
        if found.from_icepanel {
            let s = t("arch.from_icepanel", "This looks like a file of IcePanel. It's read as far as its format is known, which was never checked with a real export. Compare what's below with the original.");
            ui.colored_label(crate::ui::accent(ui.visuals().dark_mode), RichText::new(s).size(12.0));
        }
        import_notes(ui, &found.notes, &mut self.architecture.importing.line);
        for (what, n) in &found.skipped {
            if what == crate::architecture::ONLY_IDS {
                let en = "Technologies of which the file only has the id: {count}. They're called by that. Rename them, or replace them by others, on the page Technologies";
                ui.colored_label(crate::ui::accent(ui.visuals().dark_mode), RichText::new(fill("arch.only_ids", en, &[("count", &n.to_string())])).size(12.0));
                continue;
            }
            let what = match &**what {
                "diagrams" => t("arch.diagrams", "Diagrams"),
                "flows" => t("arch.flows", "Flows"),
                w => w,
            };
            let s = fill("arch.not_read", "{what} aren't imported: {count}", &[("what", what), ("count", &n.to_string())]);
            ui.label(RichText::new(s).size(12.0).weak());
        }
        if found.issues.is_empty() && !found.effects.is_empty() {
            ui.label(RichText::new(t("arch.comes_with_it", "What comes with it:")).size(12.0).strong());
            egui::ScrollArea::vertical().id_salt("effects").max_height(110.0).show(ui, |ui| {
                for l in super::relations::effect_lines(&found.effects) {
                    ui.label(RichText::new(format!("·  {l}")).size(12.0));
                }
            });
        }
        ui.add_space(4.0);
        if !found.issues.is_empty() {
            let n = found.issues.len().to_string();
            ui.colored_label(bad(ui), fill("arch.issues", "Nothing is imported before these are right: {count}", &[("count", &n)]));
            let height = 44.0;
            egui::ScrollArea::vertical().auto_shrink(false).show_rows(ui, height, found.issues.len(), |ui, range| {
                for i in &found.issues[range] {
                    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width() - 8.0, height - 4.0), Sense::click());
                    let place = match i.line {
                        Some(l) => format!("{} · {}", i.path, fill("arch.line_number", "line {number}", &[("number", &l.to_string())])),
                        None => i.path.clone(),
                    };
                    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("{}: {}", i.path, i.message)));
                    if resp.hovered() {
                        ui.painter().rect_filled(r, 5.0, ui.visuals().widgets.inactive.bg_fill);
                    }
                    let text = |ui: &Ui, s: &str, size: f32, color, y: f32| {
                        let mut job = egui::text::LayoutJob::simple_singleline(visual(s), FontId::proportional(size), color);
                        job.wrap = egui::text::TextWrapping::truncate_at_width(r.width() - 16.0);
                        let g = ui.painter().layout_job(job);
                        ui.painter().galley(r.min + vec2(8.0, y), g, color);
                    };
                    text(ui, &i.message, 13.0, ui.visuals().text_color(), 2.0);
                    text(ui, place.trim_start_matches([' ', '·']), 11.0, ui.visuals().weak_text_color(), 21.0);
                    if resp.on_hover_text(visual(&i.message)).clicked() {
                        self.architecture.importing.line = i.line;
                    }
                }
            });
            return;
        }
        egui::ScrollArea::vertical().auto_shrink(false).show_rows(ui, 22.0, found.rows.len(), |ui, range| {
            for r in &found.rows[range] {
                ui.horizontal(|ui| {
                    let (icon, what) = match r.action {
                        Action::New => (icons::PLUS, t("arch.new", "New")),
                        Action::Update => (icons::PENCIL, t("arch.changed_one", "Changed")),
                        Action::Keep => (icons::TICK, t("arch.as_it_was", "As it was")),
                        Action::Gone => (icons::DELETE, t("arch.taken_out", "Taken out")),
                    };
                    let (at, _) = ui.allocate_exact_size(vec2(16.0, 18.0), Sense::hover());
                    let ink = if r.action == Action::Keep { ui.visuals().weak_text_color() } else { ui.visuals().text_color() };
                    icons::paint(ui.painter(), at.shrink(2.0), icon, ink, 1.2);
                    let name = if r.name.is_empty() { t("arch.unnamed", "Without a name").to_string() } else { visual(&r.name) };
                    ui.add(egui::Label::new(RichText::new(name).size(13.0)).truncate());
                    ui.label(RichText::new(format!("{} · {what}", kind_of_record(r.kind))).size(12.0).weak());
                });
            }
        });
        if go {
            self.import_now(found);
        }
    }

    /// Does all of it as one step, and shows what's new.
    pub fn import_now(&mut self, found: Import) {
        let n = found.rows.iter().filter(|r| r.action != Action::Keep).count();
        if !self.may("replace") {
            return self.tell_no_right();
        }
        let Some(commands) = self.session().map(|s| found.finished(s.model(), &mut new_id, now_ms())) else { return };
        if !self.carry_out_asking("Import", commands) {
            return;
        }
        self.tell(fill("arch.imported", "Imported: {count}", &[("count", &n.to_string())]));
        let i = &mut self.architecture.importing;
        (i.text, i.file, i.looked) = Default::default();
        match found.created.first() {
            Some(first) => {
                let first = first.clone();
                self.show_in_viewer(&first);
                // all that's new is in sight
                let above: Vec<_> = {
                    let Some(m) = self.session().map(|s| s.model()) else { return };
                    found.created.iter().flat_map(|o| m.above(o)).map(|o| o.id.clone()).collect()
                };
                self.architecture.viewer.open_all(above);
            }
            None => self.turn_to(Page::Overview),
        }
    }
}

/// What was passed over or should be looked at. Each leads to its line.
fn import_notes(ui: &mut Ui, notes: &[crate::architecture::Issue], line: &mut Option<usize>) {
    if notes.is_empty() {
        return;
    }
    let title = fill("arch.import_notes", "Worth a look: {count}", &[("count", &notes.len().to_string())]);
    egui::CollapsingHeader::new(RichText::new(title).size(12.0)).id_salt("import notes").default_open(true).show(ui, |ui| {
        egui::ScrollArea::vertical().id_salt("notes").max_height(110.0).show(ui, |ui| {
            for n in notes {
                let at = n.line.map(|l| fill("arch.line_number", "line {number}", &[("number", &l.to_string())])).unwrap_or_default();
                let b = egui::Button::new(RichText::new(format!("{at}  {}", visual(&n.message))).size(12.0).weak()).frame(false).wrap();
                if ui.add(b).clicked() {
                    *line = n.line;
                }
            }
        });
    });
}

fn kind_of_record(k: Kind) -> &'static str {
    match k {
        Kind::Domain => t("arch.domain", "Domain"),
        Kind::Object => t("arch.object", "Object"),
        Kind::Connection => t("arch.connection", "Connection"),
        Kind::TagGroup => t("arch.tag_group", "Tag group"),
        Kind::Tag => t("arch.tag", "Tag"),
        Kind::Technology => t("arch.technology", "Technology"),
        Kind::Team => t("arch.team", "Team"),
        Kind::Diagram => t("arch.diagram", "Diagram"),
        _ => "",
    }
}
