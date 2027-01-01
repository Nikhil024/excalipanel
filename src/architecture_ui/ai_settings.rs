//! What AI may do with architecture projects. All of it is off at first.

use super::App;
use crate::ai::{self, Access, Service};
use crate::architecture::Id;
use crate::lang::{plain, t};
use crate::ui::{bad, wrapped};
use egui::{RichText, Ui};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Where Ollama listens, which most use for that.
const HERE: &str = "http://localhost:11434/v1";

/// Kept with the preferences of this computer, and never in a project. The key is that of the service for drawings.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AiSettings {
    /// Whether a service may be asked at all. As long as it's off, nothing is sent.
    pub on: bool,
    /// Whether it may get pictures too.
    pub pictures: bool,
    /// Whether AI apps can change models, and not only read them and draw.
    pub changes: bool,
    /// Whether only a service on this computer is asked.
    pub local: bool,
    local_address: String,
    local_model: String,
    /// Other models than those for drawings, by their service.
    models: BTreeMap<Service, String>,
    /// The domains that nothing is sent of, by the project.
    withheld: BTreeMap<Id, BTreeSet<Id>>,
}

impl AiSettings {
    pub fn local_address(&self) -> &str {
        if self.local_address.is_empty() { HERE } else { &self.local_address }
    }

    pub fn set_local(&mut self, address: &str, model: &str) {
        (self.local_address, self.local_model) = (address.trim().trim_end_matches('/').into(), model.trim().into());
    }

    pub fn set_model(&mut self, service: Service, model: &str) {
        if model.trim().is_empty() {
            self.models.remove(&service);
        } else {
            self.models.insert(service, model.trim().into());
        }
    }

    pub fn withheld(&self, project: &str) -> BTreeSet<Id> {
        self.withheld.get(project).cloned().unwrap_or_default()
    }

    pub fn withhold(&mut self, project: &str, domain: &str, on: bool) {
        let all = self.withheld.entry(project.into()).or_default();
        if on { all.insert(domain.into()) } else { all.remove(domain) };
        if all.is_empty() {
            self.withheld.remove(project);
        }
    }

    /// What's needed to ask the service that's chosen here. This is the only way to one for architecture projects, so
    /// nothing gets out while it's off, or to elsewhere while it's to stay on this computer.
    pub fn access(&self, usual: &ai::Settings) -> Result<Access, String> {
        if !self.on {
            return Err(plain("arch.ai_off", "AI is off for architecture projects. Nothing was sent.").into());
        }
        if self.local {
            if !ai::is_here(self.local_address()) {
                return Err(plain("arch.ai_not_here", "This address isn't on this computer. Nothing was sent.").into());
            }
            if self.local_model.is_empty() {
                return Err(plain("arch.ai_no_model", "Enter the name of a model in the preferences first.").into());
            }
            // it needs no key, and gets none
            return Ok(Access { service: Service::Compatible, address: self.local_address().into(), key: String::new(), model: self.local_model.clone() });
        }
        if !usual.is_ready() {
            return Err(plain("app.no_service", "First choose an AI service and enter its key in the preferences.").into());
        }
        let mut a = usual.access()?;
        if let Some(m) = self.models.get(&a.service) {
            a.model = m.clone();
        }
        Ok(a)
    }
}

/// What's asked of the server about the service that a page may ask.
#[derive(Default)]
pub struct Asks {
    waiting: Option<std::sync::mpsc::Receiver<Result<serde_json::Value, crate::shared::Trouble>>>,
    /// What it took last.
    noted: Option<Option<String>>,
    problem: Option<String>,
    key: String,
}

impl App {
    /// The same page in a browser. A key is only in the page, or in the browser if somebody wants that, and never at the server.
    pub(crate) fn ai_in_a_page(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let small = |ui: &mut Ui, s: &str| wrapped(ui, s, |t| t.size(12.0).weak());
        let Some((account, allowed)) = self.shared().map(|x| (x.account.clone(), x.info.settings["ai"] == true)) else {
            return small(ui, plain("arch.ai_page_none", "AI is for landscapes. There's none here."));
        };
        ui.strong(t("arch.projects", "Architecture projects"));
        if !allowed {
            return wrapped(ui, plain("arch.ai_not_there", "The organization of this landscape doesn't let AI be used on it"), |t| t);
        }
        let (on, service) = (self.prefs.architecture_ai.on, self.prefs.ai.service);
        ui.checkbox(&mut self.prefs.architecture_ai.on, t("arch.ai_on", "Let AI explain models and suggest texts for them"));
        small(ui, plain("arch.ai_page_about", "This page asks a service that you choose, with a key of your own. You see what's sent each time before it goes. The server of this page is never asked, and never gets your key."));
        ui.add_space(6.0);
        let mut changed = self.prefs.architecture_ai.on != on;
        if self.prefs.architecture_ai.on {
            changed |= self.service_of_page(ui);
        }
        if self.prefs.ai.service != service {
            self.architecture.asks.key.clear();
        }
        if changed {
            self.save_preferences();
        }
        // the browser lets a page ask only what the server said when it was loaded
        let wanted = self.prefs.architecture_ai.on.then(|| ai::origin(self.prefs.ai.address())).flatten();
        let a = &mut self.architecture.asks;
        if let Some(r) = a.waiting.as_ref().and_then(|w| w.try_recv().ok()) {
            a.waiting = None;
            match r {
                Ok(v) => (a.noted, a.problem) = (Some(v["asks"].as_str().map(Into::into)), None),
                Err(e) => a.problem = Some(e.to_string()),
            }
        }
        let may = a.noted.clone().unwrap_or_else(page_may_ask);
        ui.add_space(8.0);
        if let Some(p) = &a.problem {
            ui.colored_label(bad(ui), crate::lang::visual(p));
        }
        if a.waiting.is_some() {
            ui.spinner();
        } else if may != wanted {
            let text = match &wanted {
                Some(w) => crate::lang::fill("arch.ai_page_let", "Your browser doesn't let this page ask {address} yet. It lets it ask only this server, and one service if you say so here.", &[("address", w)]),
                None => t("arch.ai_page_still", "Your browser still lets this page ask a service.").to_string(),
            };
            wrapped(ui, &text, |t| t);
            let label = if wanted.is_some() { t("arch.ai_page_allow", "Let it ask this service") } else { t("arch.ai_page_forbid", "Don't let it any more") };
            if ui.button(label).clicked() {
                let body = serde_json::json!({ "address": wanted });
                self.architecture.asks.waiting = Some(crate::shared::asking(&ctx, move || async move { account.ask("PUT", "/me/asks", Some(&body)).await }));
            }
        } else if page_may_ask() != wanted {
            wrapped(ui, plain("arch.ai_page_again", "Load the page again, so that your browser knows."), |t| t);
            #[cfg(target_arch = "wasm32")]
            if ui.button(t("arch.load_again", "Load the page again")).clicked() {
                crate::web::go("");
            }
        }
    }

    /// Gives whether something was changed that's to be kept.
    fn service_of_page(&mut self, ui: &mut Ui) -> bool {
        let mut changed = false;
        let before = self.prefs.ai.service;
        egui::Grid::new("service of page").num_columns(2).spacing([14.0, 8.0]).show(ui, |ui| {
            ui.label(t("app.service", "Service"));
            let b = egui::ComboBox::from_id_salt("service").selected_text(before.name()).width(300.0).show_ui(ui, |ui| {
                for s in Service::ALL {
                    ui.selectable_value(&mut self.prefs.ai.service, s, s.name());
                }
            });
            b.response.widget_info(|| {
                let mut w = egui::WidgetInfo::labeled(egui::Role::ComboBox, true, t("app.service", "Service"));
                w.current_text_value = Some(before.name().into());
                w
            });
            ui.end_row();
            if self.prefs.ai.service == Service::Compatible {
                ui.label(t("app.address", "Address"));
                let mut address = self.prefs.ai.address().to_string();
                let e = ui.add(egui::TextEdit::singleline(&mut address).id_salt("address").desired_width(300.0));
                e.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, t("app.address", "Address")));
                if e.changed() {
                    #[cfg(target_arch = "wasm32")]
                    if ai::origin(&address) != ai::origin(self.prefs.ai.address()) {
                        self.remember_key(false);
                    }
                    self.prefs.ai.move_to(&address);
                    changed = true;
                }
                ui.end_row();
            }
            ui.label(t("app.key", "API key"));
            ui.horizontal(|ui| {
                if self.prefs.ai.has_key() {
                    #[cfg(target_arch = "wasm32")]
                    let kept = self.remembers_key();
                    #[cfg(not(target_arch = "wasm32"))]
                    let kept = false;
                    ui.label(if kept { t("arch.key_kept", "Here, and remembered by this browser") } else { t("arch.key_here", "Here, as long as this page is open") });
                    if ui.button(t("buttons.remove", "Remove")).clicked() {
                        self.prefs.ai.set_key("");
                        #[cfg(target_arch = "wasm32")]
                        self.remember_key(false);
                    }
                    return;
                }
                let key = &mut self.architecture.asks.key;
                let hint = if self.prefs.ai.service == Service::Compatible { t("app.key_optional", "Only if it needs one") } else { "" };
                let e = ui.add(egui::TextEdit::singleline(key).id_salt("key").password(true).hint_text(hint).desired_width(190.0));
                e.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, t("app.key", "API key")));
                let some = !key.trim().is_empty();
                if ui.add_enabled(some, egui::Button::new(t("arch.use_key", "Use it"))).clicked() || some && e.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    let key = std::mem::take(key);
                    self.prefs.ai.set_key(&key);
                }
            });
            ui.end_row();
            ui.label(t("app.model", "Model"));
            let mut model = self.prefs.ai.model().to_string();
            let e = ui.add(egui::TextEdit::singleline(&mut model).id_salt("model").desired_width(300.0));
            e.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, t("app.model", "Model")));
            if e.changed() {
                self.prefs.ai.set_model(&model);
                changed = true;
            }
            ui.end_row();
        });
        #[cfg(target_arch = "wasm32")]
        if self.prefs.ai.has_key() {
            let mut kept = self.remembers_key();
            if ui.checkbox(&mut kept, t("arch.remember_key", "Have this browser remember the key")).changed() {
                self.remember_key(kept);
            }
            wrapped(ui, plain("arch.remember_key_about", "It's kept as it is, so whoever can use this browser as you could read it. Signing out of the server here forgets it. Use a key with a limit, that you can take back."), |t| t.size(12.0).weak());
        }
        if let Some(page) = self.prefs.ai.service.keys_page()
            && ui.button(t("app.get_key", "Get a key")).clicked()
        {
            self.open_page(page);
        }
        changed || self.prefs.ai.service != before
    }

    /// The part of the preferences for these.
    pub(crate) fn architecture_ai_page(&mut self, ui: &mut Ui) {
        ui.add_space(12.0);
        ui.separator();
        ui.add_space(4.0);
        ui.strong(t("arch.projects", "Architecture projects"));
        let before = self.prefs.architecture_ai.clone();
        let refused = self.prefs.refuse_agents;
        let usual = self.prefs.ai.model().to_string();
        let service = self.prefs.ai.service;
        let s = &mut self.prefs.architecture_ai;
        let small = |ui: &mut Ui, s: &str| wrapped(ui, s, |t| t.size(12.0).weak());
        ui.checkbox(&mut s.on, t("arch.ai_on", "Let AI explain models and suggest texts for them"));
        small(ui, plain("arch.ai_on_about", "You see what's sent each time before it goes, and it changes nothing by itself. As long as this is off, nothing is sent."));
        ui.add_enabled_ui(s.on, |ui| {
            ui.checkbox(&mut s.pictures, t("arch.ai_pictures", "Also let it read pictures of maps and sketches"));
            ui.add_space(4.0);
            ui.radio_value(&mut s.local, false, t("arch.ai_usual", "Ask the service above"));
            ui.radio_value(&mut s.local, true, t("arch.ai_local", "Only ask a model on this computer, such as with Ollama"));
            egui::Grid::new("architecture ai").num_columns(2).spacing([14.0, 8.0]).show(ui, |ui| {
                let label = t("arch.ai_model", "Model for architecture");
                let field = |ui: &mut Ui, label: &str, text: &mut String, hint: &str| {
                    ui.label(label);
                    let e = ui.add(egui::TextEdit::singleline(text).id_salt(label).hint_text(hint).desired_width(300.0));
                    e.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, label));
                    ui.end_row();
                };
                if s.local {
                    let mut address = if s.local_address.is_empty() { HERE.into() } else { s.local_address.clone() };
                    let mut model = s.local_model.clone();
                    field(ui, t("arch.ai_address", "Address on this computer"), &mut address, HERE);
                    field(ui, label, &mut model, "");
                    s.set_local(if address == HERE { "" } else { &address }, &model);
                } else {
                    let mut model = s.models.get(&service).cloned().unwrap_or_default();
                    field(ui, label, &mut model, &usual);
                    s.set_model(service, &model);
                }
            });
            if s.local && !ai::is_here(s.local_address()) {
                ui.label(RichText::new(t("arch.ai_only_here", "Only an address of this computer can be used, such as http://localhost:11434/v1")).size(12.0).color(bad(ui)));
            }
        });
        ui.add_space(8.0);
        ui.add_enabled(!refused, egui::Checkbox::new(&mut s.changes, t("arch.ai_changes", "Let AI apps change architecture models")));
        small(ui, plain("arch.ai_changes_about", "Without it they can read models, draw on diagrams and propose things for you to accept. With it they can also change and delete objects, connections, diagrams, flows and decisions. Each time is one step to undo."));
        if self.prefs.architecture_ai != before {
            self.save_preferences();
        }
    }
}

/// The one address besides the server's that the browser lets this page ask, if there's one.
fn page_may_ask() -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    return App::page_may_ask();
    #[cfg(not(target_arch = "wasm32"))]
    None
}
