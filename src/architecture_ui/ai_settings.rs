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

impl App {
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
