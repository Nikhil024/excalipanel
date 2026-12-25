//! The preferences: a list of pages, and the page next to it.

use crate::ai::Service;
use crate::app::{App, Page};
use crate::color;
use crate::connect::{Client, Connections, Status};
use crate::lang::{self, LANGUAGES, plain, t};
use crate::ui::{BAD, TOOLS, color_row, paragraph, wrapped};
use egui::{Color32, Frame, RichText, Ui, vec2};

const PAGES: [Page; 4] = [Page::Appearance, Page::Shortcuts, Page::Ai, Page::Language];

impl Page {
    fn name(self) -> &'static str {
        match self {
            Page::Appearance => t("labels.theme", "Appearance"),
            Page::Shortcuts => t("helpDialog.shortcuts", "Keyboard shortcuts"),
            Page::Ai => t("app.ai", "AI"),
            Page::Language => t("labels.language", "Language"),
        }
    }
}

impl App {
    /// Gives whether to stay open.
    pub fn preferences(&mut self, ui: &mut Ui, page: &mut Page) -> bool {
        let screen = ui.ctx().content_rect().size();
        let size = vec2((screen.x - 60.0).min(740.0), (screen.y - 80.0).min(640.0));
        ui.set_width(size.x);
        ui.heading(t("labels.preferences", "Preferences"));
        ui.add_space(4.0);
        let body = vec2(size.x, size.y - 90.0);
        ui.allocate_ui_with_layout(body, egui::Layout::left_to_right(egui::Align::Min), |ui| {
            ui.set_min_height(body.y);
            ui.vertical(|ui| {
                ui.set_width(170.0);
                ui.spacing_mut().item_spacing.y = 2.0;
                for p in PAGES {
                    let b = egui::Button::selectable(*page == p, p.name()).min_size(vec2(170.0, 30.0)).wrap();
                    if ui.add(b).clicked() {
                        *page = p;
                    }
                }
            });
            ui.separator();
            ui.vertical(|ui| {
                egui::ScrollArea::vertical().id_salt(*page as usize).max_height(body.y).auto_shrink(false).show(ui, |ui| {
                    ui.set_width(size.x - 215.0);
                    match *page {
                        Page::Appearance => self.appearance(ui),
                        Page::Shortcuts => shortcuts(ui),
                        Page::Ai => self.ai_page(ui),
                        Page::Language => self.language_page(ui),
                    }
                });
            });
        });
        ui.separator();
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| !ui.button(t("buttons.close", "Close")).clicked()).inner
    }

    fn appearance(&mut self, ui: &mut Ui) {
        ui.strong(t("labels.theme", "Theme"));
        let mut dark = self.prefs.dark;
        ui.horizontal(|ui| {
            ui.radio_value(&mut dark, false, t("buttons.lightMode", "Light mode"));
            ui.add_space(12.0);
            ui.radio_value(&mut dark, true, t("buttons.darkMode", "Dark mode"));
        });
        if dark != self.prefs.dark {
            self.toggle_dark();
        }
        ui.add_space(14.0);
        ui.strong(t("labels.canvasBackground", "Canvas background"));
        let now = self.ed.scene.background().to_string();
        if let Some(c) = color_row(ui, "canvas", &color::CANVAS_PICKS, &now, self.prefs.dark) {
            self.ed.set_background(&c);
        }
        wrapped(ui, plain("app.background_note", "The background is saved with each drawing."), |t| t.size(12.0).weak());
    }

    fn language_page(&mut self, ui: &mut Ui) {
        let now = LANGUAGES.iter().find(|l| l.code == self.prefs.language).map_or("en", |l| l.code);
        ui.columns(2, |cols| {
            let half = LANGUAGES.len().div_ceil(2);
            for (ui, list) in cols.iter_mut().zip(LANGUAGES.chunks(half)) {
                for l in list {
                    let name = lang::visual(l.name);
                    let b = egui::Button::selectable(l.code == now, name).min_size(vec2(ui.available_width(), 25.0));
                    if ui.add(b).clicked() {
                        self.prefs.language = l.code.into();
                        lang::set(l.code);
                        self.save_preferences();
                    }
                }
            }
        });
    }

    fn ai_page(&mut self, ui: &mut Ui) {
        self.service(ui);
        ui.add_space(12.0);
        ui.separator();
        ui.add_space(4.0);
        let mut allow = !self.prefs.refuse_agents;
        if agents(ui, &mut allow, self.connections.as_mut()) {
            self.allow_agents(&ui.ctx().clone(), allow);
            self.save_preferences();
        }
    }
}

impl App {
    /// The service for text to diagram.
    fn service(&mut self, ui: &mut Ui) {
        ui.strong(t("labels.textToDiagram", "Text to diagram"));
        let en = "Describe a diagram, and the service you choose here draws it. What you write is sent to that service, which may charge you for it.";
        wrapped(ui, plain("app.text_about", en), |t| t);
        ui.add_space(2.0);
        let ctx = ui.ctx().clone();
        let before = self.prefs.ai.service;
        let mut changed = false;
        egui::Grid::new("service").num_columns(2).spacing([14.0, 8.0]).show(ui, |ui| {
            ui.label(t("app.service", "Service"));
            egui::ComboBox::from_id_salt("service").selected_text(before.name()).width(300.0).show_ui(ui, |ui| {
                for s in Service::ALL {
                    ui.selectable_value(&mut self.prefs.ai.service, s, s.name());
                }
            });
            ui.end_row();

            if self.prefs.ai.service == Service::Compatible {
                ui.label(t("app.address", "Address"));
                let mut address = self.prefs.ai.address().to_string();
                if ui.add(egui::TextEdit::singleline(&mut address).id_salt("address").desired_width(300.0)).changed() {
                    self.prefs.ai.set_address(&address);
                    self.describe.models = None;
                    changed = true;
                }
                ui.end_row();
            }

            ui.label(t("app.key", "API key"));
            ui.horizontal(|ui| self.key(ui));
            ui.end_row();

            ui.label(t("app.model", "Model"));
            ui.horizontal(|ui| {
                let mut model = self.prefs.ai.model().to_string();
                let edit = egui::TextEdit::singleline(&mut model).id_salt("model").desired_width(190.0);
                let mut other = ui.add(edit).changed();
                let choose = ui.menu_button(t("app.choose", "Choose"), |ui| {
                    ui.set_min_width(260.0);
                    match &self.describe.models {
                        None => drop(ui.spinner()),
                        Some(Err(e)) => wrapped(ui, e, |t| t.color(BAD)),
                        Some(Ok(list)) => drop(egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                            for m in list {
                                if ui.selectable_label(*m == model, m).clicked() {
                                    model = m.clone();
                                    other = true;
                                    ui.close();
                                }
                            }
                        })),
                    }
                });
                if choose.response.clicked() && !matches!(self.describe.models, Some(Ok(_))) {
                    self.look_for_models(&ctx);
                }
                if other {
                    self.prefs.ai.set_model(&model);
                    changed = true;
                }
            });
            ui.end_row();
        });
        if self.prefs.ai.service != before {
            // the list and the half-typed key belong to the other one
            (self.describe.models, self.describe.looking) = (None, None);
            ui.data_mut(|d| d.remove::<String>(egui::Id::unique("key")));
            changed = true;
        }
        if changed {
            self.save_preferences();
        }
    }

    fn key(&mut self, ui: &mut Ui) {
        if self.prefs.ai.has_key() {
            ui.label(RichText::new(t("app.key_saved", "Saved, encrypted by Windows")).color(good(ui)));
            if ui.button(t("buttons.remove", "Remove")).clicked() {
                self.prefs.ai.set_key("");
                self.describe.models = None;
                self.save_preferences();
            }
            return;
        }
        // not kept anywhere until it's saved
        let id = egui::Id::unique("key");
        let mut key = ui.data(|d| d.get_temp::<String>(id)).unwrap_or_default();
        let hint = if self.prefs.ai.service == Service::Compatible { t("app.key_optional", "Only if it needs one") } else { "" };
        let edit = ui.add(egui::TextEdit::singleline(&mut key).id_salt("key").password(true).hint_text(hint).desired_width(190.0));
        let enter = edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        let some = !key.trim().is_empty();
        if ui.add_enabled(some, egui::Button::new(t("app.save_key", "Save key"))).clicked() || enter && some {
            if self.prefs.ai.set_key(&key) {
                self.save_preferences();
            } else {
                self.say(&ui.ctx().clone(), t("app.cant_encrypt", "Windows couldn't encrypt the key, so it isn't saved"));
            }
            self.describe.models = None;
            key.clear();
        }
        ui.data_mut(|d| d.insert_temp(id, key));
        if let Some(page) = self.prefs.ai.service.keys_page()
            && ui.button(t("app.get_key", "Get a key")).on_hover_text(page).clicked()
        {
            self.open_page(page);
        }
    }
}

/// Connects AI apps. Gives whether access was changed.
fn agents(ui: &mut Ui, allow: &mut bool, connections: Option<&mut Connections>) -> bool {
    ui.strong(t("app.apps", "Draw with AI apps"));
    let en = "Apps like Claude can look at the drawing that's open here, and add to it, change it, open and save drawings when you ask them to.";
    paragraph(ui, "app.apps_about", en);
    let changed = ui.checkbox(allow, t("app.apps_allow", "Let AI apps see and change drawings")).changed();
    ui.add_space(4.0);
    if let Some(c) = connections {
        ui.add_enabled_ui(*allow, |ui| {
            for app in Client::ALL {
                connection(ui, c, app);
            }
            ui.add_space(4.0);
            egui::CollapsingHeader::new(t("app.by_hand", "Set up by hand")).show(ui, |ui| by_hand(ui, &c.program.display().to_string()));
        });
    }
    changed
}

/// One app in the list of those to connect.
fn connection(ui: &mut Ui, c: &mut Connections, app: Client) {
    let status = c.statuses.map(|s| s[app as usize]);
    let busy = c.busy == Some(app);
    let about = match (app, status) {
        (_, None) => plain("app.looking", "Looking for it…"),
        (_, Some(Status::Missing)) => plain("app.missing", "Not on this computer"),
        (_, Some(Status::Connected)) => plain("app.connected", "Connected"),
        (_, Some(Status::Moved)) => plain("app.moved", "Connected to a copy of this program in another place"),
        (Client::Code, _) => plain("app.code_about", "In a terminal, and the Code tab of the Claude desktop app"),
        (Client::Chats, _) => plain("app.chats_about", "The chats of the Claude desktop app"),
        (Client::Cursor | Client::VsCode, _) => plain("app.confirm_about", "It asks you to confirm"),
    };
    ui.separator();
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.set_width(360.0);
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.strong(lang::visual(app.name()));
            let color = (status == Some(Status::Connected)).then(|| good(ui));
            wrapped(ui, about, |t| color.into_iter().fold(t.size(12.0), |t, c| t.color(c)));
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if busy {
                ui.spinner();
                return;
            }
            let (label, connect) = match status {
                Some(Status::Connected) if app == Client::Code => (t("app.disconnect", "Disconnect"), false),
                // the editors remove it themselves
                Some(Status::Connected) => return,
                Some(Status::Moved) => (t("app.fix", "Fix"), true),
                _ => (t("app.connect", "Connect"), true),
            };
            let possible = c.busy.is_none() && !matches!(status, None | Some(Status::Missing));
            let button = ui.add_enabled(possible, egui::Button::new(label));
            button.widget_info(|| {
                egui::WidgetInfo::labeled(egui::Role::Button, possible, format!("{label} {}", app.name()))
            });
            if button.clicked() {
                let ctx = ui.ctx().clone();
                c.connect(&ctx, app, connect);
            }
        });
    });
    match &c.note {
        Some((a, Ok(m))) if *a == app => {
            let color = good(ui);
            wrapped(ui, m, |t| t.color(color));
        },
        Some((a, Err(m))) if *a == app => wrapped(ui, m, |t| t.color(BAD)),
        _ => {}
    }
}

fn good(ui: &Ui) -> Color32 {
    if ui.visuals().dark_mode { Color32::from_rgb(0x69, 0xdb, 0x7c) } else { Color32::from_rgb(0x2b, 0x8a, 0x3e) }
}

fn by_hand(ui: &mut Ui, program: &str) {
    let en = "Any app that supports MCP can start this program with --mcp. Most have a settings file for that, where this goes:";
    paragraph(ui, "app.hand_about", en);
    let config = serde_json::json!({ "mcpServers": { "excalidraw": { "command": program, "args": ["--mcp"] } } });
    let config = serde_json::to_string_pretty(&config).expect("plain data");
    Frame::new().fill(ui.visuals().extreme_bg_color).corner_radius(6).inner_margin(8).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.monospace(&config);
    });
    if ui.button(t("labels.copy", "Copy")).clicked() {
        ui.copy_text(config);
    }
    let en = "If the file lists other servers already, add only the “excalidraw” part to them. Then restart the app.";
    paragraph(ui, "app.hand_more", en);
}

/// All shortcuts, to look up.
fn shortcuts(ui: &mut Ui) {
    let section = |ui: &mut Ui, name: &str| {
        ui.add_space(8.0);
        ui.strong(name);
    };
    let row = |ui: &mut Ui, what: &str, keys: &str| {
        ui.horizontal(|ui| {
            ui.label(what);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(RichText::new(lang::visual(keys)).size(12.0).weak());
            });
        });
    };
    let list = |ui: &mut Ui, rows: &[(&str, &'static str, &str)]| {
        for (key, english, keys) in rows {
            row(ui, t(key, english), keys);
        }
    };
    let (space, wheel) = (plain("keys.spacebar", "Space"), plain("keys.mmb", "Scroll wheel"));
    let (click, drag) = (plain("helpDialog.click", "click"), plain("helpDialog.drag", "drag"));
    let (left, right) = (plain("labels.left", "Left"), plain("labels.right", "Right"));
    let (up, down) = (plain("app.up", "Up"), plain("app.down", "Down"));
    ui.spacing_mut().item_spacing.y = 5.0;
    ui.strong(t("helpDialog.tools", "Tools"));
    for tool in TOOLS.iter().filter(|t| !t.keys().is_empty()) {
        row(ui, tool.name(), &tool.keys());
    }
    list(
        ui,
        &[
            ("toolBar.lock", "Keep selected tool active after drawing", "Q"),
            ("helpDialog.editLineArrowPoints", "Edit line/arrow points", "Enter"),
            ("helpDialog.editText", "Edit text / add label", "Enter"),
            ("helpDialog.textFinish", "Finish editing (text editor)", "Esc, Ctrl+Enter"),
            ("helpDialog.textNewLine", "Add new line (text editor)", "Enter"),
            ("helpDialog.preventBinding", "Prevent arrow binding", "Ctrl"),
            ("app.next_arrow", "Next arrow type, with the arrow tool", "A"),
            ("app.next_color", "Next colour, with the bucket", "B"),
        ],
    );
    section(ui, t("helpDialog.view", "View"));
    list(
        ui,
        &[
            ("labels.moveCanvas", "Move canvas", &format!("{space}+{drag}, {wheel}+{drag}")),
            ("buttons.zoomIn", "Zoom in", &format!("Ctrl++, Ctrl+{wheel}")),
            ("buttons.zoomOut", "Zoom out", &format!("Ctrl+-, Ctrl+{wheel}")),
            ("buttons.resetZoom", "Reset zoom", "Ctrl+0"),
            ("helpDialog.zoomToFit", "Zoom to fit all elements", "Shift+1"),
            ("helpDialog.zoomToSelection", "Zoom to selection", "Shift+2"),
            ("labels.toggleGrid", "Show or hide the grid", "Ctrl+'"),
            ("labels.toggleTheme", "Toggle light/dark theme", "Alt+Shift+D"),
            ("helpDialog.shortcuts", "Keyboard shortcuts", "?"),
        ],
    );
    section(ui, t("helpDialog.editor", "Editor"));
    list(
        ui,
        &[
            ("app.new", "New", "Ctrl+N"),
            ("buttons.load", "Open", "Ctrl+O"),
            ("buttons.save", "Save", "Ctrl+S"),
            ("buttons.saveAs", "Save as", "Ctrl+Shift+S"),
            ("buttons.close", "Close", "Ctrl+W"),
            ("app.switch_tabs", "Switch tabs", "Ctrl+Tab, Ctrl+Shift+Tab"),
            ("buttons.exportImage", "Export image...", "Ctrl+Shift+E"),
            ("buttons.undo", "Undo", "Ctrl+Z"),
            ("buttons.redo", "Redo", "Ctrl+Y, Ctrl+Shift+Z"),
            ("labels.selectAll", "Select all", "Ctrl+A"),
            ("app.select_below", "Select what's below", &format!("Alt+{click}")),
            ("labels.cut", "Cut", "Ctrl+X"),
            ("labels.copy", "Copy", "Ctrl+C"),
            ("labels.paste", "Paste", "Ctrl+V"),
            ("labels.copyStyles", "Copy styles", "Ctrl+Alt+C"),
            ("labels.pasteStyles", "Paste styles", "Ctrl+Alt+V"),
            ("labels.duplicateSelection", "Duplicate", &format!("Ctrl+D, Alt+{drag}")),
            ("labels.delete", "Delete", "Del"),
            ("labels.group", "Group selection", "Ctrl+G"),
            ("labels.ungroup", "Ungroup selection", "Ctrl+Shift+G"),
            ("labels.sendToBack", "Send to back", "Ctrl+Shift+["),
            ("labels.sendBackward", "Send backward", "Ctrl+["),
            ("labels.bringForward", "Bring forward", "Ctrl+]"),
            ("labels.bringToFront", "Bring to front", "Ctrl+Shift+]"),
            ("labels.alignLeft", "Align left", &format!("Ctrl+Shift+{left}")),
            ("labels.alignRight", "Align right", &format!("Ctrl+Shift+{right}")),
            ("labels.alignTop", "Align top", &format!("Ctrl+Shift+{up}")),
            ("labels.alignBottom", "Align bottom", &format!("Ctrl+Shift+{down}")),
            ("labels.flipHorizontal", "Flip horizontal", "Shift+H"),
            ("labels.flipVertical", "Flip vertical", "Shift+V"),
            ("helpDialog.toggleElementLock", "Lock selection", "Ctrl+Shift+L"),
            ("app.keep_proportions", "Keep proportions or angle, while dragging", "Shift"),
            ("app.from_center", "From the centre, while dragging", "Alt"),
        ],
    );
}
