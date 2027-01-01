//! Landscapes and domains: switching between them, copying them and deleting them.

use super::{App, ArchitectureDialog, ENDING, Page, fields};
use crate::app::Dialog;
use crate::architecture::{Command, Id, Kind, Project, Session, amounts, copied_into, files_of};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::model::{new_id, now_ms};
use crate::ui::{BAD, bad, danger_item, icon_button, item, wrapped};
use egui::{Context, RichText, Ui};
use serde_json::json;
use std::path::PathBuf;

/// Another landscape, open or in a file that was open lately.
#[derive(Clone, Debug, PartialEq)]
pub enum Other {
    Open(u64),
    File(PathBuf),
}

/// The beginning of a description, as there's room for in a list.
pub(super) fn first_words(text: &str) -> String {
    const MOST: usize = 110;
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if line.chars().count() <= MOST { line } else { format!("{}…", line.chars().take(MOST - 1).collect::<String>().trim_end()) }
}

impl App {
    /// The domain that lists are about, or nothing for all.
    pub fn chosen_domain(&self) -> Option<Id> {
        let d = self.architecture.domain.clone()?;
        self.session()?.model().domains.contains_key(&d).then_some(d)
    }

    pub fn domain_of_lists(&mut self, domain: Option<&str>) {
        self.architecture.domain = domain.map(Into::into);
    }

    /// To choose a domain or all of them, if there are several.
    pub(super) fn domain_pick(&mut self, ui: &mut Ui, salt: &str) {
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        if m.domains.len() < 2 {
            return;
        }
        let mut domains: Vec<_> = m.domains.values().collect();
        domains.sort_by(|a, b| a.order.total_cmp(&b.order).then_with(|| a.name.cmp(&b.name)));
        let mut all: Vec<(Option<Id>, String, String)> = domains.iter().map(|d| (Some(d.id.clone()), visual(&d.name), first_words(&d.description))).collect();
        all.insert(0, (None, t("arch.all_domains", "All domains").into(), String::new()));
        let width = ui.available_width();
        ui.scope(|ui| {
            // it fills a panel, but not a page
            ui.set_max_width(if width > 320.0 { 180.0 } else { width });
            let now = self.chosen_domain();
            let shown = all.iter().find(|a| a.0 == now).map_or(String::new(), |a| a.1.clone());
            let b = egui::ComboBox::from_id_salt(salt).width(ui.available_width()).truncate().height(320.0).selected_text(shown.clone()).show_ui(ui, |ui| {
                ui.set_min_width(230.0);
                for (id, name, about) in &all {
                    let mut resp = ui.selectable_label(*id == now, name);
                    // what it's about is below its name, and belongs to what's clicked
                    if !about.is_empty() {
                        let l = egui::Label::new(RichText::new(visual(about)).size(11.5).weak()).wrap().sense(egui::Sense::click()).selectable(false);
                        let room = egui::Layout::left_to_right(egui::Align::Min);
                        resp |= ui.with_layout(room, |ui| {
                            ui.add_space(6.0);
                            ui.add(l)
                        }).inner;
                    }
                    if resp.clicked() {
                        self.architecture.domain = id.clone();
                        ui.close();
                    }
                }
            });
            b.response.widget_info(|| {
                let mut w = egui::WidgetInfo::labeled(egui::Role::ComboBox, true, t("arch.domain", "Domain"));
                w.current_text_value = Some(shown.clone());
                w
            });
        });
    }

    /// The other landscapes there are to go to, with their names.
    fn other_landscapes(&self) -> Vec<(Other, String)> {
        let here = self.arch.as_ref().map(|v| v.project);
        let open = self.projects.iter().filter(|p| Some(p.key) != here);
        let mut all: Vec<(Other, String)> = open.map(|p| (Other::Open(p.key), p.session.model().landscape.name.clone())).collect();
        let known = |f: &PathBuf| self.projects.iter().any(|p| p.session.path.as_ref().is_some_and(|p| crate::app::same_file(p, f)));
        for f in self.prefs.recent.iter().filter(|f| f.extension().is_some_and(|e| e == ENDING) && !known(f)) {
            all.push((Other::File(f.clone()), f.file_stem().unwrap_or_default().to_string_lossy().into_owned()));
        }
        all
    }

    pub(super) fn landscape_menu(&mut self, ui: &mut Ui) {
        let b = icon_button(ui, icons::MORE, t("arch.landscape", "Landscape"), false, true, 28.0, "");
        egui::Popup::menu(&b).show(|ui| {
            ui.set_width(230.0);
            let Some(l) = self.session().map(|s| s.model().landscape.clone()) else { return };
            if !self.view {
                if item(ui, t("arch.name_and_description", "Name and description…"), "") {
                    self.ask_details(Kind::Landscape, &l.id);
                }
                if item(ui, t("arch.new_domain_more", "New domain…"), "") {
                    self.ask_new_domain();
                }
                if item(ui, t("arch.new_landscape_more", "New landscape diagram…"), "") {
                    self.ask_landscape_diagram();
                }
                if item(ui, t("arch.new_environment_more", "New environment…"), "") {
                    self.ask_new_environment();
                }
                self.words_entry(ui);
                ui.separator();
            }
            if !crate::IN_A_PAGE {
                if item(ui, t("arch.duplicate_landscape", "Duplicate as a new landscape"), "") {
                    self.duplicate_landscape();
                }
                ui.separator();
            }
            if !self.view && self.may("replace") && item(ui, t("arch.import_model", "Import a model…"), "") {
                self.ask_import();
            }
            self.picture_entry(ui);
            if item(ui, t("arch.export_menu", "Export…"), "") {
                self.ask_give(Some(crate::architecture::Scope::Landscape), None);
            }
            ui.separator();
            self.sharing_entries(ui);
            self.follow_entry(ui);
            let others = self.other_landscapes();
            if !others.is_empty() {
                ui.separator();
                ui.label(RichText::new(t("arch.switch_to", "Switch to")).size(12.0).weak());
                for (o, name) in &others {
                    if item(ui, &visual(name), "") {
                        self.switch_landscape(&ui.ctx().clone(), o);
                    }
                }
                ui.label(RichText::new(t("arch.copy_into", "Copy all of this into")).size(12.0).weak());
                for (o, name) in &others {
                    if item(ui, &fill("arch.into", "Into {name}", &[("name", name)]), "") {
                        self.copy_landscape_into(&ui.ctx().clone(), o);
                    }
                }
            }
            if self.session().is_some_and(|s| s.path.is_some()) {
                ui.separator();
                if danger_item(ui, t("arch.delete_landscape", "Delete this landscape…")) {
                    self.settle();
                    self.dialog = Some(Dialog::Architecture(ArchitectureDialog::DeleteLandscape { problem: None }));
                }
            }
        });
    }

    /// Shows another landscape, in the tab it's open in or in a new one.
    pub fn switch_landscape(&mut self, ctx: &Context, to: &Other) {
        match to {
            Other::Open(key) => {
                if let Some(i) = (0..self.tabs_len()).find(|i| self.tab_project(*i) == Some(*key)) {
                    self.show_tab(i);
                }
            }
            Other::File(f) => self.open_path(ctx, f),
        }
        self.architecture.domain = None;
    }

    /// Opens a copy, which isn't in a file yet.
    pub fn duplicate_landscape(&mut self) {
        if !self.may("export") {
            return self.tell_no_right();
        }
        self.settle();
        let Some(s) = self.session() else { return };
        let name = fill("arch.name_of_copy", "{name} copy", &[("name", &s.model().landscape.name)]);
        // what's looked at, which may be a version or a proposal
        let shown = Project { model: s.model().clone(), ..s.project().clone() };
        let copy = shown.duplicate(&name, &mut new_id, now_ms());
        self.show_project(Session::new(copy));
    }

    /// Puts a copy of all that's here into another landscape, as domains of its own.
    pub fn copy_landscape_into(&mut self, ctx: &Context, to: &Other) {
        if !self.may("export") {
            return self.tell_no_right();
        }
        self.settle();
        let Some(from) = self.session().map(|s| Project { model: s.model().clone(), ..s.project().clone() }) else { return };
        let here = self.arch.as_ref().map(|v| v.project);
        self.switch_landscape(ctx, to);
        if self.arch.as_ref().map(|v| v.project) == here {
            // it couldn't be opened, and that was said
            return;
        }
        if !self.may("replace") {
            return self.tell_no_right();
        }
        let Project { model, files, .. } = from;
        let Some(s) = self.session_mut() else { return };
        let (commands, _) = copied_into(s.model(), &model, &mut new_id);
        s.add_files(&files_of(&model, &files));
        let name = &model.landscape.name;
        if self.carry_out(&format!("Copy {name} into this"), commands) {
            self.tell(fill("arch.copied_here", "{name} was copied into this landscape", &[("name", name)]));
        }
    }

    /// Has a domain be the one that's shown first.
    pub(super) fn make_default_domain(&mut self, id: &str) {
        let Some(l) = self.session().map(|s| s.model().landscape.id.clone()) else { return };
        let c = Command::Patch { kind: Kind::Landscape, id: l, fields: fields(json!({ "defaultDomain": id })) };
        self.carry_out("Change the first domain", vec![c]);
    }

    /// Returns whether it stays open.
    pub(super) fn delete_landscape_dialog(&mut self, ui: &mut Ui, problem: &mut Option<String>) -> bool {
        let Some((name, path, [o, c, d])) = self.session().and_then(|s| {
            Some((s.model().landscape.name.clone(), s.path.clone()?, amounts(s.model(), None).map(|n| n.to_string())))
        }) else {
            return false;
        };
        ui.set_width(420.0);
        ui.heading(t("arch.delete_landscape_ask", "Delete this landscape?"));
        let values = [("name", &*name), ("objects", &*o), ("connections", &*c), ("diagrams", &*d)];
        let en = "“{name}” has {objects} objects, {connections} connections and {diagrams} diagrams. Its file is deleted from this computer, and this can't be undone.";
        wrapped(ui, &fill("arch.delete_landscape_about", en, &values), |t| t);
        ui.label(RichText::new(path.to_string_lossy()).size(12.0).weak());
        if let Some(p) = problem {
            ui.colored_label(bad(ui), visual(p));
        }
        ui.add_space(6.0);
        let mut keep = true;
        ui.horizontal(|ui| {
            let b = egui::Button::new(RichText::new(t("arch.delete_file", "Delete the file")).color(egui::Color32::WHITE)).fill(BAD);
            if ui.add(b).clicked() {
                match std::fs::remove_file(&path) {
                    Ok(()) => {
                        keep = false;
                        self.forget_landscape(&path);
                    }
                    Err(e) => *problem = Some(e.to_string()),
                }
            }
            keep &= !ui.button(t("buttons.cancel", "Cancel")).clicked();
        });
        keep
    }

    /// Closes all tabs of the landscape in front, whose file is gone.
    fn forget_landscape(&mut self, path: &std::path::Path) {
        self.prefs.recent.retain(|p| p != path);
        self.save_preferences();
        let Some(key) = self.arch.as_ref().map(|v| v.project) else { return };
        while let Some(i) = (0..self.tabs_len()).rev().find(|i| self.tab_project(*i) == Some(key)) {
            let last = self.tabs_len() == 1;
            self.drop_tab(i);
            if last {
                break;
            }
        }
    }

    /// Leads to the page with all diagrams of a domain.
    pub(super) fn diagrams_of_domain(&mut self, id: &str) {
        self.architecture.domain = Some(id.into());
        self.turn_to(Page::Diagrams);
    }
}
