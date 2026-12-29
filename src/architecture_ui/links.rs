//! The links of an object or a connection: to its code, a runbook, a ticket or a file. Where one leads is shown before
//! it's opened, and only web pages, mail addresses and files are.

use super::inspector::head;
use super::knowledge::KnowledgeDialog;
use super::table::cell;
use super::objects::square;
use super::ArchitectureDialog;
use crate::app::{App, Dialog};
use crate::architecture::links::{self, Target, target};
use crate::architecture::{Id, Kind, Link};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::model::new_id;
use crate::ui::{bad, danger_item, first_button, icon_button, item, wrapped};
use egui::{Key, RichText, Sense, Ui, vec2};
use serde_json::json;
use std::path::PathBuf;

const WEB: &str = "O10 10 7.5 7.5 O10 10 3.2 7.5 M2.5 10 L17.5 10";
const MAIL: &str = "M2.5 5 L17.5 5 L17.5 15 L2.5 15 Z M2.5 5.5 L10 11 L17.5 5.5";
pub(super) const FILE: &str = "M5 2.5 L12 2.5 L15.5 6 L15.5 17.5 L5 17.5 Z M12 2.5 L12 6 L15.5 6";
const NOWHERE: &str = "O10 10 7.5 7.5 M4.7 4.7 L15.3 15.3";

fn icon(t: &Target) -> &'static str {
    match t {
        Target::Web(_) => WEB,
        Target::Mail(_) => MAIL,
        Target::File(_) => FILE,
        Target::Refused => NOWHERE,
    }
}

/// What a link leads to, in words.
fn what(target: &Target) -> &'static str {
    match target {
        Target::Web(_) => t("arch.link_web", "A web page. It opens in your browser."),
        Target::Mail(_) => t("arch.link_mail", "A mail address. It opens in your mail program."),
        Target::File(_) => t("arch.link_file", "A file on this computer. Others who get this project can't open it, and it's left out of what's shared."),
        Target::Refused => t("arch.link_refused", "This can't be opened. Links lead to web pages, mail addresses or files."),
    }
}

/// Whether the system would run it.
fn runs(path: &std::path::Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if path.metadata().is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0) {
            return true;
        }
    }
    links::is_program(path)
}

impl App {
    fn links_of(&self, kind: Kind, of: &str) -> Vec<Link> {
        let Some(m) = self.session().map(|s| s.model()) else { return vec![] };
        match kind {
            Kind::Object => m.objects.get(of).map(|o| o.links.clone()),
            Kind::Decision => m.decisions.get(of).map(|d| d.links.clone()),
            _ => m.connections.get(of).map(|c| c.links.clone()),
        }
        .unwrap_or_default()
    }

    fn set_links(&mut self, label: &str, kind: Kind, of: &str, links: &[Link]) {
        self.patch(label, kind, of, json!({ "links": links }));
    }

    pub(super) fn link_part(&mut self, ui: &mut Ui, kind: Kind, of: &str) {
        let links = self.links_of(kind, of);
        if links.is_empty() && self.view {
            return;
        }
        head(ui, t("arch.links", "Links"));
        let mut wanted = None;
        for (i, l) in links.iter().enumerate() {
            let to = target(&l.url);
            let name = if l.name.is_empty() { &l.url } else { &l.name };
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                let more = if self.view { 0.0 } else { 26.0 };
                let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width() - more, 24.0), Sense::click());
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, name));
                let v = ui.visuals();
                if resp.hovered() || resp.has_focus() {
                    ui.painter().rect_filled(r, 5.0, v.widgets.inactive.bg_fill);
                }
                let ink = if to == Target::Refused { bad(ui) } else { v.text_color() };
                icons::paint(ui.painter(), square(r.left() + 10.0, r, 14.0), icon(&to), ink, 1.2);
                let mut room = r.with_min_x(r.left() + 23.0).with_max_x(r.right() - 4.0);
                if matches!(to, Target::File(_)) {
                    // so that it's clear without opening it
                    let text = t("arch.local", "local");
                    let g = ui.painter().layout_no_wrap(text.into(), egui::FontId::proportional(11.0), v.weak_text_color());
                    let at = egui::pos2(room.right() - g.size().x, r.center().y - g.size().y / 2.0);
                    room = room.with_max_x(at.x - 6.0);
                    ui.painter().galley(at, g, v.weak_text_color());
                }
                cell(ui.painter(), room, &visual(name), ink, 13.0);
                if resp.on_hover_text(visual(&l.url)).clicked() {
                    self.ask_open(&l.url);
                }
                if self.view {
                    return;
                }
                let label = fill("arch.change_link", "Change {name}", &[("name", name)]);
                let b = icon_button(ui, icons::MORE, &label, false, true, 24.0, "");
                egui::Popup::menu(&b).show(|ui| {
                    ui.set_width(170.0);
                    if item(ui, t("arch.edit_link", "Edit link…"), "") {
                        let d = KnowledgeDialog::Link { kind, of: of.into(), id: Some(l.id.clone()), name: l.name.clone(), url: l.url.clone(), fresh: true };
                        self.dialog = Some(Dialog::Architecture(ArchitectureDialog::Knowledge(d)));
                    }
                    let mut other = links.clone();
                    if i > 0 && item(ui, t("arch.move_up", "Move up"), "") {
                        other.swap(i, i - 1);
                        wanted = Some(("Reorder links", other));
                    } else if i + 1 < links.len() && item(ui, t("arch.move_down", "Move down"), "") {
                        other.swap(i, i + 1);
                        wanted = Some(("Reorder links", other));
                    } else if danger_item(ui, t("arch.remove_link", "Remove link")) {
                        other.remove(i);
                        wanted = Some(("Remove link", other));
                    }
                });
            });
        }
        if let Some((label, links)) = wanted {
            return self.set_links(label, kind, of, &links);
        }
        if !self.view && ui.add(egui::Button::new(RichText::new(t("arch.add_link", "Add a link")).size(13.0)).min_size(vec2(ui.available_width(), 24.0))).clicked() {
            self.settle();
            let d = KnowledgeDialog::Link { kind, of: of.into(), id: None, name: String::new(), url: String::new(), fresh: true };
            self.dialog = Some(Dialog::Architecture(ArchitectureDialog::Knowledge(d)));
        }
    }

    /// Shows where a link leads. It's only opened from there.
    pub fn ask_open(&mut self, link: &str) {
        self.settle();
        self.dialog = Some(Dialog::Architecture(ArchitectureDialog::Knowledge(KnowledgeDialog::Open { link: link.into() })));
    }

    /// The file a link leads to, or why it can't be opened.
    fn file_of(&self, path: &str) -> Result<PathBuf, String> {
        let project = self.session().and_then(|s| s.path.as_deref());
        let Some(full) = links::full_path(path, project) else {
            return Err(t("arch.save_first", "It's next to the project's file. Save the project first.").into());
        };
        // a link in the file system can have another name than what it leads to
        let Ok(real) = full.canonicalize() else { return Err(t("arch.file_missing", "That file isn't there.").into()) };
        if runs(&real) || links::is_program(&full) {
            return Err(t("arch.is_program", "That's a program, and those aren't started from links.").into());
        }
        Ok(full)
    }

    pub(super) fn link_dialog(&mut self, ui: &mut Ui, d: &mut KnowledgeDialog) -> bool {
        let mut keep = true;
        match d {
            KnowledgeDialog::Open { link } => {
                ui.set_width(440.0);
                let to = target(link);
                let (whole, problem) = match &to {
                    Target::Web(a) | Target::Mail(a) => (a.clone(), None),
                    Target::File(p) => match self.file_of(p) {
                        Ok(p) => (p.display().to_string(), None),
                        Err(e) => (p.clone(), Some(e)),
                    },
                    Target::Refused => (link.clone(), Some(what(&to).to_string())),
                };
                ui.heading(t("arch.open_link", "Open this link?"));
                egui::Frame::new().fill(ui.visuals().widgets.inactive.bg_fill).corner_radius(6).inner_margin(10).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    egui::ScrollArea::vertical().max_height(140.0).show(ui, |ui| {
                        // written out, so that nothing can hide in it
                        let shown: String = whole.chars().map(|c| if c.is_control() { '\u{fffd}' } else { c }).collect();
                        ui.add(egui::Label::new(RichText::new(shown).size(13.5)).wrap());
                    });
                });
                match &problem {
                    Some(p) => {
                        ui.colored_label(bad(ui), p);
                    }
                    None => wrapped(ui, what(&to), |t| t.weak()),
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if problem.is_none() && first_button(ui, t("arch.open", "Open"), vec2(90.0, 28.0)).clicked() {
                        keep = false;
                        self.open_page(&whole);
                    }
                    if ui.button(t("arch.copy_address", "Copy address")).clicked() {
                        ui.ctx().copy_text(whole.clone());
                        keep = false;
                    }
                    keep &= !ui.button(t("buttons.cancel", "Cancel")).clicked();
                });
            }
            KnowledgeDialog::Link { kind, of, id, name, url, fresh } => {
                ui.set_width(420.0);
                ui.heading(if id.is_some() { t("arch.edit_link_title", "Edit link") } else { t("arch.new_link", "New link") });
                let a = super::dialogs::field(ui, t("arch.address", "Address"), url, Some(fresh));
                let b = super::dialogs::field(ui, t("arch.name", "Name"), name, None);
                let to = target(url);
                if url.trim().is_empty() {
                    ui.label(RichText::new(t("arch.address_about", "Such as https://wiki.example.com/shop or docs/runbook.md")).weak());
                } else if to == Target::Refused {
                    ui.colored_label(bad(ui), what(&to));
                } else {
                    wrapped(ui, what(&to), |t| t.weak());
                }
                let enter = [a, b].iter().any(|e| e.lost_focus()) && ui.input(|i| i.key_pressed(Key::Enter));
                let ready = to != Target::Refused;
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let ok = ui.add_enabled_ui(ready, |ui| first_button(ui, t("arch.save_link", "Save link"), vec2(100.0, 28.0)).clicked()).inner;
                    if (ok || enter) && ready {
                        keep = false;
                        // an address without its scheme gets one, and a path stays as it is
                        let url = match to {
                            Target::Web(a) | Target::Mail(a) => a,
                            _ => url.trim().to_string(),
                        };
                        let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
                        self.keep_link_of(*kind, of, id.as_ref(), name, url);
                    }
                    keep &= !ui.button(t("buttons.cancel", "Cancel")).clicked();
                });
            }
            _ => {}
        }
        keep
    }

    fn keep_link_of(&mut self, kind: Kind, of: &str, id: Option<&Id>, name: String, url: String) {
        let mut links = self.links_of(kind, of);
        match links.iter_mut().find(|l| Some(&l.id) == id) {
            Some(l) => (l.name, l.url) = (name, url),
            None => links.push(Link { id: new_id(), name, url, ..Default::default() }),
        }
        self.set_links(if id.is_some() { "Edit link" } else { "Add link" }, kind, of, &links);
    }
}
