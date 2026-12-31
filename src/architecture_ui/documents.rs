//! The page with documents: pages of their own in Markdown, with what they're about and the files that are attached to them.

use super::docs::{With, Writing};
use super::inspector::{Picked, head, search_pick};
use super::objects::{at_right, looker, nothing_here, square};
use super::table::cell;
use super::written::Line;
use super::{App, fields};
use crate::app::Ask;
use crate::architecture::documents::{TooMuch, file_name, is_picture, room_for, size_text, type_of};
use crate::architecture::{Attachment, Command, Document, Id, Kind, MOST_ATTACHED, MOST_ATTACHED_IN_ALL, Record, markdown, mentions, plain_name};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::model::{FileData, new_id};
use crate::ui::{accent, first_button, icon_button};
use egui::{Context, RichText, Sense, Ui, vec2};
use serde_json::json;
use std::path::Path;
use std::sync::Arc;

pub(super) const DOCUMENT: &str = "M5 2.5 L12.5 2.5 L16 6 L16 17.5 L5 17.5 Z M12 2.5 L12 6.5 L16 6.5 M7.5 9.5 L13.5 9.5 M7.5 12 L13.5 12 M7.5 14.5 L11 14.5";
const CLIP: &str = "M14.5 9 L9 14.5 C7 16.5 3.5 13.5 5.5 11 L11.5 5 C13 3.5 15.5 6 14 7.5 L8.5 13 C7.5 14 6.3 12.8 7.2 11.8 L12 7";

#[derive(Default)]
pub struct DocumentsPage {
    pub search: String,
    pub tag: Option<Id>,
    pub chosen: Option<Id>,
    pub(super) read: Option<((Id, String, u64), Vec<markdown::Block>)>,
    /// What each says besides its name, to be looked through. For one state of the project.
    pub(super) texts: Option<((u64, u64), std::collections::HashMap<Id, String>)>,
}

/// A file that's attached, as a line. Gives whether it was clicked.
pub(super) fn file_row(ui: &mut Ui, name: &str, size: &str, most: f32) -> bool {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width().min(most), 28.0), Sense::click());
    let label = fill("arch.save_named", "Save {name}…", &[("name", name)]);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("{label} {size}")));
    let v = ui.visuals();
    let on = resp.hovered() || resp.has_focus();
    ui.painter().rect(r, 6.0, if on { v.widgets.hovered.bg_fill } else { v.widgets.inactive.bg_fill }, v.widgets.noninteractive.bg_stroke, egui::StrokeKind::Inside);
    icons::paint(ui.painter(), square(r.left() + 14.0, r, 15.0), CLIP, accent(v.dark_mode), 1.2);
    let g = ui.painter().layout_no_wrap(size.into(), egui::FontId::proportional(11.5), v.weak_text_color());
    let right = r.right() - 30.0 - g.size().x;
    cell(ui.painter(), r.with_min_x(r.left() + 27.0).with_max_x(right - 8.0), &visual(name), v.text_color(), 13.0);
    ui.painter().galley(egui::pos2(right, r.center().y - g.size().y / 2.0), g, v.weak_text_color());
    icons::paint(ui.painter(), square(r.right() - 14.0, r, 13.0), "M10 3 L10 13 M6 9 L10 13 L14 9 M4 16.5 L16 16.5", v.weak_text_color(), 1.3);
    resp.on_hover_text(label).clicked()
}

impl App {
    pub fn new_document(&mut self, about: Option<(Kind, Id)>) {
        let mut d = Document { id: new_id(), title: t("arch.untitled_document", "Untitled document").into(), ..Default::default() };
        match about {
            Some((Kind::Object, id)) => d.objects.push(id),
            Some((Kind::Diagram, id)) => d.diagrams.push(id),
            Some((Kind::Decision, id)) => d.decisions.push(id),
            _ => {}
        }
        let id = d.id.clone();
        if self.carry_out(&format!("Add {}", d.title), vec![Command::Put { record: Record::Document(Arc::new(d)) }]) {
            self.show_written(Kind::Document, &id);
        }
    }

    // --------------------------------------------------------------------- the page

    pub(super) fn documents_page(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            looker(ui, &mut self.architecture.documents.search, t("arch.search_documents", "Search documents..."));
            let tags: Vec<(Id, String)> = self.session().map(|s| s.model().tags.values().map(|t| (t.id.clone(), t.name.clone())).collect()).unwrap_or_default();
            if !tags.is_empty() {
                let mut want = self.architecture.documents.tag.clone();
                super::objects::narrow(ui, "f document tag", t("arch.tag_filter", "Filter by tag"), &mut want, t("arch.any_tag", "Any tag"), tags, 120.0);
                self.architecture.documents.tag = want;
            }
            if !self.view {
                at_right(ui, 270.0, |ui| {
                    if first_button(ui, t("arch.new_document", "New document"), vec2(130.0, 28.0)).clicked() {
                        self.new_document(None);
                    }
                    let b = ui.add(egui::Button::new(t("arch.pages_from", "From Markdown…")).min_size(vec2(130.0, 28.0)));
                    if crate::IN_A_PAGE {
                        if b.clicked() {
                            self.ask = Some(Ask::Pages);
                        }
                        return;
                    }
                    egui::Popup::menu(&b).show(|ui| {
                        ui.set_width(190.0);
                        if crate::ui::item(ui, t("arch.pages_of_folder", "All of a folder…"), "") {
                            self.ask = Some(Ask::PagesFolder);
                        }
                        if crate::ui::item(ui, t("arch.pages_of_files", "Some files…"), "") {
                            self.ask = Some(Ask::Pages);
                        }
                    });
                });
            }
        });
        ui.add_space(4.0);
        self.list_and_page(ui, 300.0, Self::document_list, |a, ui| {
            egui::ScrollArea::vertical().id_salt("document").auto_shrink(false).show(ui, |ui| {
                ui.set_width((ui.available_width() - 14.0).min(820.0));
                a.about_document(ui);
            });
        });
    }

    fn document_list(&mut self, ui: &mut Ui) {
        let Some((m, of)) = self.session().map(|s| (s.model().clone(), (s.number(), s.state()))) else { return };
        let wanted = plain_name(&self.architecture.documents.search);
        if !wanted.is_empty() && self.architecture.documents.texts.as_ref().is_none_or(|t| t.0 != of) {
            let all = m.documents.values().map(|d| (d.id.clone(), plain_name(&mentions::as_names(&m, &d.text)))).collect();
            self.architecture.documents.texts = Some((of, all));
        }
        let page = &self.architecture.documents;
        let words: Vec<&str> = wanted.split_whitespace().collect();
        let texts = page.texts.as_ref().map(|t| &t.1);
        let names = |d: &Document| d.objects.iter().map(|o| m.name_of(Kind::Object, o)).collect::<Vec<_>>().join(", ");
        let tags = |d: &Document| d.tags.iter().map(|x| m.name_of(Kind::Tag, x)).collect::<Vec<_>>().join(", ");
        let mut rows: Vec<Line> = m.documents.values().filter(|d| page.tag.as_ref().is_none_or(|t| d.tags.contains(t))).filter_map(|d| {
            let about = names(d);
            let title = plain_name(&format!("{} {about} {}", d.title, tags(d)));
            let text = texts.and_then(|t| t.get(&d.id)).map_or("", String::as_str);
            words.iter().all(|w| title.contains(w) || text.contains(w)).then(|| Line {
                id: d.id.clone(),
                icon: DOCUMENT,
                name: d.title.clone(),
                about: match about.is_empty() {
                    true => fill("arch.changed_on", "Changed {when}", &[("when", &super::history::when(d.updated))]),
                    false => fill("arch.about_names", "About {names}", &[("names", &about)]),
                },
                word: match d.attachments.len() {
                    0 => String::new(),
                    1 => t("arch.one_file", "1 file").into(),
                    n => fill("arch.n_files", "{n} files", &[("n", &n.to_string())]),
                },
            })
        }).collect();
        rows.sort_by_cached_key(|r| (plain_name(&r.name), r.id.clone()));
        if rows.is_empty() {
            let about = (t("arch.no_documents", "No documents yet"), t("arch.no_documents_about", "Write about more than one thing here, with links to all of them and with files, or take in pages of Markdown that you have already."));
            if nothing_here(ui, m.documents.is_empty(), about) {
                self.architecture.documents = DocumentsPage::default();
            }
            return;
        }
        if let Some(id) = self.line_list(ui, "documents", &rows, self.architecture.documents.chosen.clone().as_ref()) {
            self.settle();
            self.architecture.documents.chosen = Some(id);
        }
    }

    fn about_document(&mut self, ui: &mut Ui) {
        let chosen = self.architecture.documents.chosen.clone();
        let Some(d) = chosen.and_then(|c| self.session()?.model().documents.get(&c).cloned()) else {
            ui.add_space(30.0);
            ui.label(RichText::new(t("arch.choose_document", "Click a document to read it.")).weak());
            return;
        };
        let of = (Kind::Document, d.id.as_str());
        ui.horizontal(|ui| {
            let room = if self.view { 0.0 } else { 100.0 };
            ui.scope(|ui| {
                ui.set_max_width(ui.available_width() - room);
                ui.add(egui::Label::new(RichText::new(visual(&d.title)).size(21.0)).wrap());
            });
            if !self.view {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if first_button(ui, t("arch.write_document", "Write…"), vec2(86.0, 28.0)).clicked() {
                        self.write_about(Kind::Document, &d.id);
                    }
                });
            }
        });
        self.document_tags(ui, &d);
        ui.add_space(4.0);
        let read = (d.id.clone(), d.text.clone(), self.session().map_or(0, |s| s.state()));
        if self.architecture.documents.read.as_ref().is_none_or(|r| r.0 != read) {
            let blocks = self.read_text(&d.text);
            self.architecture.documents.read = Some((read, blocks));
        }
        let with = self.attached_to(ui.ctx(), &d.id);
        let blocks = &self.architecture.documents.read.as_ref().expect("just read").1;
        if blocks.is_empty() {
            ui.label(RichText::new(t("arch.nothing_written", "Nothing is written yet")).weak());
        }
        let open = ui.push_id("text", |ui| super::docs::show_page(ui, blocks, &with)).inner;
        if let Some(l) = open {
            return self.follow_link(&l);
        }
        ui.add_space(8.0);
        ui.separator();
        ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
        ui.scope(|ui| {
            ui.set_max_width(ui.available_width().min(460.0));
            self.document_files(ui, &d);
            if !self.view {
                self.text_field(ui, of, "title", &d.title, t("arch.title", "Title"), 1);
            }
            self.linked(ui, of, "objects", Kind::Object, &d.objects, t("arch.about_objects", "About these objects"), t("arch.add_object", "Add an object"));
            self.linked(ui, of, "diagrams", Kind::Diagram, &d.diagrams, t("arch.about_diagrams", "About these diagrams"), t("arch.add_diagram", "Add a diagram"));
            self.linked(ui, of, "decisions", Kind::Decision, &d.decisions, t("arch.about_decisions", "About these decisions"), t("arch.add_a_decision", "Add a decision"));
            self.written_end(ui, Kind::Document, &d.id, t("arch.delete_document", "Delete document"));
        });
    }

    fn document_tags(&mut self, ui: &mut Ui, d: &Document) {
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        if d.tags.is_empty() && (self.view || m.tags.is_empty()) {
            return;
        }
        let mut new = None;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 5.0;
            for x in d.tags.iter().filter_map(|x| m.tags.get(x)) {
                let (ground, ink) = super::knowledge::tag_colors(&x.color, self.prefs.dark);
                let text = RichText::new(format!(" {} ", visual(&x.name))).size(12.0).color(ink).background_color(ground);
                if self.view {
                    ui.label(text);
                } else if ui.add(egui::Button::new(text).frame(false)).on_hover_text(fill("arch.take_away", "Remove {name}", &[("name", &x.name)])).clicked() {
                    new = Some(d.tags.iter().filter(|i| **i != x.id).cloned().collect::<Vec<_>>());
                }
            }
            if self.view {
                return;
            }
            ui.scope(|ui| {
                ui.set_max_width(110.0);
                let all = super::objects::all_or(ui, None, || m.tags.values().filter(|x| !d.tags.contains(&x.id)).map(|x| (x.id.clone(), x.name.clone())).collect());
                if let Some(Picked::One(x)) = search_pick(ui, "document tag", t("arch.add_tag", "Add a tag"), None, t("arch.add_tag", "Add a tag"), all, false) {
                    new = Some(d.tags.iter().cloned().chain([x]).collect());
                }
            });
        });
        if let Some(l) = new {
            self.patch(&format!("Change tags of {}", d.title), Kind::Document, &d.id, json!({ "tags": l }));
        }
    }

    fn document_files(&mut self, ui: &mut Ui, d: &Document) {
        if d.attachments.is_empty() && self.view {
            return;
        }
        head(ui, t("arch.attached", "Attached files"));
        let mut gone = None;
        for (id, a) in &d.attachments {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                let room = ui.available_width() - if self.view { 0.0 } else { 26.0 };
                if file_row(ui, &a.name, &size_text(a.size), room) {
                    self.save_attachment(id);
                }
                if !self.view && icon_button(ui, icons::CLOSE, &fill("arch.take_away", "Remove {name}", &[("name", &a.name)]), false, true, 22.0, "").clicked() {
                    gone = Some(id.clone());
                }
            });
        }
        if !self.view {
            self.attach_line(ui, &d.id);
        }
        if let Some(id) = gone {
            let name = d.attachments[&id].name.clone();
            self.patch(&format!("Remove {name}"), Kind::Document, &d.id, json!({ "attachments": { id: null } }));
        }
    }

    // --------------------------------------------------------------------- files

    /// A button to attach something, and what else can be done for that.
    pub(super) fn attach_line(&mut self, ui: &mut Ui, document: &str) {
        ui.horizontal(|ui| {
            if ui.button(RichText::new(t("arch.attach", "Attach a file…")).size(12.5)).clicked() {
                self.architecture.attach_to = Some(document.into());
                self.ask = Some(Ask::Attach);
            }
            let about = fill("arch.attach_about", "Or drop it here, or paste a picture. Up to {n} MB each", &[("n", &(MOST_ATTACHED >> 20).to_string())]);
            ui.label(RichText::new(about).size(11.5).weak());
        });
    }

    /// Adds a file to a document. Gives its id and whether it's a picture, or says why it can't be.
    fn attach_file(&mut self, document: &str, name: &str, bytes: &[u8]) -> Option<(Id, bool)> {
        let m = self.session()?.model();
        if !m.documents.contains_key(document) {
            return None;
        }
        let name = file_name(name);
        let why = match room_for(m, bytes.len() as u64) {
            Ok(()) => None,
            Err(TooMuch::Empty) => Some(t("arch.file_empty", "There's nothing in it").to_string()),
            Err(TooMuch::One) => Some(fill("arch.file_too_large", "It's larger than {n} MB", &[("n", &(MOST_ATTACHED >> 20).to_string())])),
            Err(TooMuch::InAll) => Some(fill("arch.files_too_large", "All attached files together can have {n} MB", &[("n", &(MOST_ATTACHED_IN_ALL >> 20).to_string())])),
        };
        if let Some(why) = why {
            self.tell(fill("arch.cant_attach", "{name} can't be attached: {why}", &[("name", &name), ("why", &why)]));
            return None;
        }
        let f = FileData::from_bytes(type_of(&name, bytes), bytes);
        let (id, picture) = (f.id.clone(), is_picture(&f.mime_type));
        let a = Attachment { name: name.clone(), size: bytes.len() as u64, extra: Default::default() };
        if let Some(s) = self.session_mut() {
            s.add_files(&[(id.clone(), Arc::new(f))].into_iter().collect());
        }
        let c = Command::Patch { kind: Kind::Document, id: document.into(), fields: fields(json!({ "attachments": { id.clone(): a } })) };
        self.carry_out(&format!("Attach {name}"), vec![c]).then_some((id, picture))
    }

    /// Attaches files from this computer to the document that was asked for, or that's open.
    pub(crate) fn attach_files(&mut self, paths: &[std::path::PathBuf]) {
        let open = self.architecture.attach_to.take().or_else(|| self.architecture.documents.chosen.clone());
        let writing = self.architecture.writing.as_ref().map(|w| w.document().clone());
        let Some(document) = writing.or(open) else { return };
        // while it's written, what's named goes into the text
        let w = self.architecture.writing.take();
        for p in paths.iter().take(50) {
            let name = crate::app::file_name(p);
            // looked at before all of it is read
            if std::fs::metadata(p).is_ok_and(|m| m.len() > MOST_ATTACHED) {
                let why = fill("arch.file_too_large", "It's larger than {n} MB", &[("n", &(MOST_ATTACHED >> 20).to_string())]);
                self.tell(fill("arch.cant_attach", "{name} can't be attached: {why}", &[("name", &name), ("why", &why)]));
                continue;
            }
            match crate::app::read_file(p) {
                Ok(b) => {
                    if let Some((id, picture)) = self.attach_file(&document, &name, &b).filter(|_| w.is_some()) {
                        self.architecture.attached_now.push((id, name, picture));
                    }
                }
                Err(e) => self.tell(fill("arch.cant_read_file", "{name} can't be read: {why}", &[("name", &name), ("why", &e.to_string())])),
            }
        }
        self.architecture.writing = w;
    }

    /// Whether a page takes what's dropped on it, and does so.
    pub(crate) fn take_dropped_here(&mut self, paths: &[std::path::PathBuf]) -> bool {
        // then another project can still be opened like that, and nothing else is taken
        let opens = |p: &std::path::PathBuf| p.extension().and_then(|e| e.to_str()).is_some_and(|e| ["excalipanel", "excalidraw"].contains(&e.to_lowercase().as_str()));
        if self.view || !paths.is_empty() && paths.iter().all(opens) {
            return false;
        }
        match self.page() {
            Some(super::Page::Documents) if self.architecture.documents.chosen.is_some() || self.architecture.writing.is_some() => self.attach_files(paths),
            Some(super::Page::Documents) => self.read_pages(paths),
            Some(super::Page::Contracts) => paths.iter().take(20).for_each(|p| self.contract_from(p)),
            _ => return false,
        }
        true
    }

    /// What's dropped or pasted while a document is written. It's named where the cursor is.
    pub(super) fn attach_what_comes(&mut self, ctx: &Context, w: &mut Writing) {
        let document = w.document().clone();
        let pictures: Vec<Arc<egui::ColorImage>> = ctx.input_mut(|i| {
            let all = i.events.iter().filter_map(|e| if let egui::Event::PasteImage(p) = e { Some(p.clone()) } else { None }).collect();
            i.events.retain(|e| !matches!(e, egui::Event::PasteImage(_)));
            all
        });
        for p in pictures {
            let Some(png) = png_of(&p) else { continue };
            let name = format!("{} {}.png", t("arch.pasted_picture", "Picture"), crate::architecture::now().format("%Y-%m-%d %H-%M-%S"));
            if let Some((id, picture)) = self.attach_file(&document, &name, &png) {
                self.architecture.attached_now.push((id, name, picture));
            }
        }
        for (id, name, picture) in std::mem::take(&mut self.architecture.attached_now) {
            let link = mentions::attachment(&name, &id);
            w.insert(ctx, &if picture { format!("!{link}\n") } else { link });
        }
    }

    /// The files of a document, as its text shows them.
    pub(super) fn attached_to(&self, ctx: &Context, document: &str) -> With {
        let Some(s) = self.session() else { return With::default() };
        let Some(d) = s.model().documents.get(document) else { return With::default() };
        let files = &s.project().files;
        let unpacked = |id: &Id, f: &FileData| -> Option<egui::TextureHandle> {
            if let Some(t) = self.architecture.pictures.borrow().get(id) {
                return Some(t.clone());
            }
            // one that's enormous once it's unpacked isn't shown
            if !fits(&f.bytes()?) {
                return None;
            }
            let p = self.canvas.images.get(id, files)?;
            let (w, h) = (p.width() as usize, p.height() as usize);
            let most = ctx.input(|i| i.max_texture_side).min(4096);
            if w > most || h > most {
                return None;
            }
            let image = egui::ColorImage::from_rgba_premultiplied([w, h], p.data());
            let t = ctx.load_texture(id, image, egui::TextureOptions::LINEAR);
            self.architecture.pictures.borrow_mut().insert(id.clone(), t.clone());
            Some(t)
        };
        let picture = |id: &Id| {
            let f = files.get(id).filter(|f| is_picture(&f.mime_type) && !self.architecture.no_pictures.borrow().contains(id))?;
            let t = unpacked(id, f);
            if t.is_none() {
                self.architecture.no_pictures.borrow_mut().insert(id.clone());
            }
            t
        };
        // only those that the text shows are unpacked
        let shown = |id: &Id| d.text.contains(id.as_str()) || self.architecture.writing.is_some();
        With { files: d.attachments.iter().map(|(id, a)| (id.clone(), (a.name.clone(), size_text(a.size), if shown(id) { picture(id) } else { None }))).collect() }
    }

    fn attachment(&self, id: &str) -> Option<(String, Arc<FileData>)> {
        let s = self.session()?;
        let a = s.model().documents.values().find_map(|d| d.attachments.get(id))?;
        Some((file_name(&a.name), s.project().files.get(id)?.clone()))
    }

    /// Asks where an attached file is to go. It's never opened from here.
    pub fn save_attachment(&mut self, id: &str) {
        if self.attachment(id).is_none() {
            return self.tell(t("arch.file_not_here", "That file isn't here yet, or is gone"));
        }
        self.architecture.saving = Some(id.into());
        self.ask = Some(Ask::SaveAttachment);
    }

    /// What the file that's saved is called.
    pub(crate) fn attachment_name(&self) -> Option<String> {
        Some(self.attachment(self.architecture.saving.as_ref()?)?.0)
    }

    pub(crate) fn save_attachment_to(&mut self, p: &Path) {
        let Some((name, f)) = self.architecture.saving.take().and_then(|id| self.attachment(&id)) else { return };
        let done = f.bytes().ok_or_else(|| "it's damaged".to_string()).and_then(|b| crate::app::write_file(p, &b).map_err(|e| e.to_string()));
        self.tell(match done {
            Ok(()) => fill("arch.given", "Saved {name}", &[("name", &crate::app::file_name(p))]),
            Err(e) => fill("arch.cant_save_file", "{name} can't be saved: {why}", &[("name", &name), ("why", &e)]),
        });
    }
}

/// Whether a picture can be unpacked without taking up a great deal of memory.
fn fits(bytes: &[u8]) -> bool {
    match image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format().ok().filter(|r| r.format().is_some()) {
        Some(r) => r.into_dimensions().is_ok_and(|(w, h)| u64::from(w) * u64::from(h) <= 40_000_000),
        // a vector image has no size of its own, and is drawn as large as it says up to a limit
        None => bytes.len() <= 4 << 20,
    }
}

fn png_of(p: &egui::ColorImage) -> Option<Vec<u8>> {
    let [w, h] = p.resolution();
    let data: Vec<u8> = p.pixels().iter().flat_map(|c| c.to_srgba_unmultiplied()).collect();
    let i = image::RgbaImage::from_raw(w as u32, h as u32, data)?;
    let mut out = std::io::Cursor::new(vec![]);
    i.write_to(&mut out, image::ImageFormat::Png).ok()?;
    Some(out.into_inner())
}
