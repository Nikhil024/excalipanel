//! Documents and decisions from Markdown files of a folder: looked at first, and only taken over if somebody says so. The files are only
//! read, and links in the file system aren't followed.

use super::{App, KnowledgeDialog, Page as Shown};
use crate::app::Dialog;
use crate::architecture::documents::{As, MOST_DEEP, MOST_ENTRIES, MOST_PAGES, Page, page, pictures_of, taken};
use crate::architecture::{Kind, MOST_ATTACHED, MOST_ATTACHED_IN_ALL, MOST_IN_DOCUMENT, Record};
use crate::lang::{fill, t, visual};
use crate::model::{new_id, now_ms};
use crate::ui::{first_button, wrapped};
use egui::{RichText, Ui, vec2};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// The pages that were found, before anything is done with them.
pub struct Pages {
    /// The folder, if it's one.
    folder: Option<PathBuf>,
    pub all: Vec<Page>,
    pub ticked: BTreeSet<String>,
    /// Those that can't be read, with the reason.
    pub troubles: Vec<(String, String)>,
    /// Whether there was more than what's looked at.
    pub cut: bool,
}

/// Folders with what others wrote, or what's made by programs.
fn is_looked_into(name: &str) -> bool {
    !name.starts_with('.') && !matches!(name, "node_modules" | "target" | "vendor" | "dist" | "build" | "out" | "__pycache__" | "bower_components")
}

fn is_page(name: &str) -> bool {
    name.rsplit_once('.').is_some_and(|(_, e)| matches!(e.to_ascii_lowercase().as_str(), "md" | "markdown"))
}

fn within(folder: &Path) -> (Vec<PathBuf>, bool) {
    let (mut out, mut cut, mut seen) = (vec![], false, 0);
    let mut next = vec![(folder.to_path_buf(), 0)];
    while let Some((dir, deep)) = next.pop() {
        let Ok(all) = std::fs::read_dir(&dir) else { continue };
        let mut all: Vec<_> = all.flatten().take(MOST_ENTRIES).collect();
        all.sort_by_key(|e| std::cmp::Reverse(e.file_name()));
        for e in all {
            seen += 1;
            if seen > MOST_ENTRIES || out.len() >= MOST_PAGES {
                return (out, true);
            }
            // what a link is isn't looked at, so it's neither of these
            let Ok(kind) = e.file_type() else { continue };
            let name = e.file_name().to_string_lossy().to_string();
            if kind.is_dir() && is_looked_into(&name) {
                if deep < MOST_DEEP { next.push((e.path(), deep + 1)) } else { cut = true }
            } else if kind.is_file() && is_page(&name) {
                out.push(e.path());
            }
        }
    }
    out.sort();
    (out, cut)
}

impl App {
    /// Looks at Markdown files, or at all that there are in a folder.
    pub fn read_pages(&mut self, paths: &[PathBuf]) {
        self.settle();
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        let folder = paths.first().filter(|p| p.is_dir()).cloned();
        let (files, cut) = match &folder {
            Some(f) => within(f),
            None => (paths.iter().filter(|p| is_page(&crate::app::file_name(p))).take(MOST_PAGES).cloned().collect(), paths.len() > MOST_PAGES),
        };
        let mut x = Pages { folder: folder.clone(), all: vec![], ticked: BTreeSet::new(), troubles: vec![], cut };
        for p in files {
            let path = folder.as_deref().and_then(|f| p.strip_prefix(f).ok()).map_or_else(|| crate::app::file_name(&p), |r| r.to_string_lossy().replace('\\', "/"));
            let read = if std::fs::metadata(&p).is_ok_and(|m| m.len() > MOST_IN_DOCUMENT as u64) { Err(fill("arch.larger_kb", "it's larger than {n} kB", &[("n", &(MOST_IN_DOCUMENT >> 10).to_string())])) } else { crate::app::read_file(&p).map_err(|e| e.to_string()) };
            match read.and_then(|b| if b.len() > MOST_IN_DOCUMENT { Err(fill("arch.larger_kb", "it's larger than {n} kB", &[("n", &(MOST_IN_DOCUMENT >> 10).to_string())])) } else { String::from_utf8(b).map_err(|_| t("arch.no_text_file", "it isn't text").to_string()) }) {
                Ok(text) => {
                    let new = page(&m, &path, &text);
                    if !new.known {
                        x.ticked.insert(path);
                    }
                    x.all.push(new);
                }
                Err(e) => x.troubles.push((path, e)),
            }
        }
        self.dialog = Some(Dialog::Architecture(super::ArchitectureDialog::Knowledge(KnowledgeDialog::Pages(x))));
    }

    /// Returns whether it stays open.
    pub(super) fn pages_dialog(&mut self, ui: &mut Ui, x: &mut Pages) -> bool {
        ui.set_width(600.0);
        ui.heading(t("arch.pages_title", "Documents and decisions from Markdown"));
        if x.all.is_empty() && x.troubles.is_empty() {
            wrapped(ui, t("arch.no_pages", "There are no Markdown files (.md) there."), |t| t.weak());
            ui.add_space(6.0);
            return !ui.button(t("buttons.close", "Close")).clicked();
        }
        wrapped(ui, t("arch.pages_about", "The files are only read, and never changed. Links between those that you take over become links between the documents, and pictures of the folder are attached."), |t| t.size(12.5).weak());
        if x.cut {
            wrapped(ui, t("arch.pages_cut", "There's more in this folder than is looked at."), |t| t.size(12.5).weak());
        }
        ui.horizontal(|ui| {
            if ui.button(RichText::new(t("arch.tick_all", "All")).size(12.5)).clicked() {
                x.ticked = x.all.iter().map(|p| p.path.clone()).collect();
            }
            if ui.button(RichText::new(t("arch.tick_new", "Only what's new")).size(12.5)).clicked() {
                x.ticked = x.all.iter().filter(|p| !p.known).map(|p| p.path.clone()).collect();
            }
            if ui.button(RichText::new(t("arch.tick_none", "None")).size(12.5)).clicked() {
                x.ticked.clear();
            }
        });
        ui.add_space(3.0);
        egui::ScrollArea::vertical().max_height(330.0).auto_shrink([false, true]).show_rows(ui, 38.0, x.all.len() + x.troubles.len(), |ui, seen| {
            for i in seen {
                ui.vertical(|ui| {
                    ui.set_height(38.0 - ui.spacing().item_spacing.y);
                    ui.spacing_mut().item_spacing.y = 0.0;
                    let Some(p) = x.all.get_mut(i) else {
                        let (path, why) = &x.troubles[i - x.all.len()];
                        ui.add(egui::Label::new(RichText::new(visual(path)).size(13.0)).truncate());
                        ui.colored_label(crate::ui::bad(ui), RichText::new(visual(why)).size(12.0));
                        return;
                    };
                    let mut on = x.ticked.contains(&p.path);
                    ui.horizontal(|ui| {
                        ui.set_height(19.0);
                        ui.scope(|ui| {
                            ui.set_max_width(ui.available_width() - 130.0);
                            if ui.checkbox(&mut on, RichText::new(visual(&p.title)).size(13.5)).changed() {
                                if on { x.ticked.insert(p.path.clone()) } else { x.ticked.remove(&p.path) };
                            }
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            // a page that has what a decision has can still be meant as a document
                            let word = |a: As| if a == As::Decision { t("arch.decision", "Decision") } else { t("arch.document", "Document") };
                            if p.decision.title.is_empty() {
                                ui.label(RichText::new(word(p.kind)).size(12.0).weak());
                            } else if ui.button(RichText::new(word(p.kind)).size(12.0)).on_hover_text(t("arch.other_kind", "Take it as the other one")).clicked() {
                                p.kind = if p.kind == As::Decision { As::Document } else { As::Decision };
                            }
                        });
                    });
                    ui.horizontal(|ui| {
                        ui.add_space(22.0);
                        let more = if p.known { format!("  ·  {}", t("arch.page_known", "there's one with this name already")) } else { String::new() };
                        ui.add(egui::Label::new(RichText::new(visual(&format!("{}{more}", p.path))).size(12.0).weak()).truncate());
                    });
                });
            }
        });
        ui.add_space(6.0);
        let mut keep = true;
        ui.horizontal(|ui| {
            let n = x.ticked.len();
            let go = ui.add_enabled_ui(n > 0, |ui| first_button(ui, &fill("arch.take_n_pages", "Take over {n}", &[("n", &n.to_string())]), vec2(130.0, 28.0)).clicked()).inner;
            if go {
                keep = !self.take_pages(x);
            }
            if ui.button(t("buttons.cancel", "Cancel")).clicked() {
                keep = false;
            }
        });
        keep
    }

    fn take_pages(&mut self, x: &Pages) -> bool {
        self.settle();
        let Some(m) = self.session().map(|s| s.model().clone()) else { return false };
        let pages: Vec<&Page> = x.all.iter().filter(|p| x.ticked.contains(&p.path)).collect();
        let mut pictures: BTreeMap<String, Vec<u8>> = BTreeMap::new();
        if let Some(folder) = x.folder.as_deref().and_then(|f| f.canonicalize().ok()) {
            let mut all = 0;
            for path in pages.iter().filter(|p| p.kind == As::Document).flat_map(|p| pictures_of(p)) {
                // with links of the file system followed it still has to be in the folder
                let Some(full) = folder.join(&path).canonicalize().ok().filter(|p| p.starts_with(&folder) && p.is_file()) else { continue };
                let size = std::fs::metadata(&full).map_or(u64::MAX, |m| m.len());
                if pictures.contains_key(&path) || size > MOST_ATTACHED || all + size > MOST_ATTACHED_IN_ALL {
                    continue;
                }
                if let Ok(b) = crate::app::read_file(&full) {
                    all += b.len() as u64;
                    pictures.insert(path, b);
                }
            }
        }
        let author = self.prefs.author.clone();
        let made = taken(&m, &pages, &pictures, &author, now_ms(), &mut new_id);
        if let Some(s) = self.session_mut() {
            s.add_files(&made.files.iter().map(|f| (f.id.clone(), f.clone())).collect());
        }
        let first = made.commands.iter().find_map(|c| match c {
            crate::architecture::Command::Put { record: Record::Document(d) } => Some((Kind::Document, d.id.clone())),
            _ => None,
        });
        let n = made.commands.len();
        if !self.carry_out(&format!("Take over {n} pages of Markdown"), made.commands) {
            return false;
        }
        match first {
            Some((k, id)) => self.show_written(k, &id),
            None => self.turn_to(Shown::Decisions),
        }
        let mut told = fill("arch.pages_taken", "Taken over: {n}", &[("n", &n.to_string())]);
        if made.loose > 0 {
            told += &format!(". {}", fill("arch.links_lost", "Links to files that aren't here are only text now: {n}", &[("n", &made.loose.to_string())]));
        }
        if made.left > 0 {
            told += &format!(". {}", fill("arch.pictures_left", "Pictures there was no room for: {n}", &[("n", &made.left.to_string())]));
        }
        self.tell(told);
        true
    }
}
