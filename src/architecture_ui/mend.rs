//! Asks what's to become of the steps of flows, before something is changed that they're about.

use super::flows::{step_name, trouble_text};
use super::{App, ArchitectureDialog};
use crate::app::Dialog;
use crate::architecture::flows::{self, Harm, Mend};
use crate::architecture::{Command, tried};
use crate::lang::{fill, t, visual};
use crate::model::now_ms;
use crate::ui::first_button;
use egui::{RichText, Ui, vec2};

/// A change that waits for an answer.
#[derive(Clone, Debug)]
pub struct Mending {
    pub label: String,
    pub commands: Vec<Command>,
    pub harms: Vec<Harm>,
    pub how: Mend,
}

impl App {
    /// The steps of flows that commands would harm.
    pub(super) fn harm_of(&self, commands: &[Command]) -> Vec<Harm> {
        let Some(m) = self.session().map(|s| s.model()).filter(|m| !m.flows.is_empty()) else { return vec![] };
        tried(m, commands, now_ms()).map(|after| flows::harmed(m, &after)).unwrap_or_default()
    }

    /// Does something for the user, or asks first if flows need what's changed. Tells whether it was done.
    pub fn carry_out_asking(&mut self, label: &str, commands: Vec<Command>) -> bool {
        self.settle();
        self.carry_out_now_asking(label, commands)
    }

    pub(super) fn carry_out_now_asking(&mut self, label: &str, commands: Vec<Command>) -> bool {
        let harms = self.harm_of(&commands);
        if harms.is_empty() {
            return self.carry_out_now(label, commands);
        }
        let how = if harms.iter().any(|h| h.trouble == flows::Trouble::Moved) { Mend::Follow } else { Mend::Leave };
        self.dialog = Some(Dialog::Architecture(ArchitectureDialog::Mend(Mending { label: label.into(), commands, harms, how })));
        // what was changed on the diagram isn't yet
        self.refresh_view();
        false
    }

    /// Returns whether it stays open.
    pub(super) fn mend_dialog(&mut self, ui: &mut Ui, q: &mut Mending) -> bool {
        ui.set_width(440.0);
        ui.heading(t("arch.flows_need_this", "Flows need this"));
        let Some(m) = self.session().map(|s| s.model().clone()) else { return false };
        ui.label(fill("arch.flows_need_about", "“{what}” leaves these steps without what they're about:", &[("what", &q.label)]));
        egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
            let mut last = None;
            for h in &q.harms {
                let Some(f) = m.flows.get(&h.flow) else { continue };
                if last.replace(&h.flow) != Some(&h.flow) {
                    ui.add_space(2.0);
                    ui.label(RichText::new(visual(&f.name)).strong().size(13.0));
                }
                if let Some(s) = flows::step(&f.steps, &h.step) {
                    ui.label(RichText::new(format!("{}   {}", h.number, visual(&step_name(&m, s)))).size(13.0));
                    ui.label(RichText::new(trouble_text(&s.kind, h.trouble)).size(11.0).weak());
                }
            }
        });
        ui.add_space(6.0);
        if q.harms.iter().any(|h| h.trouble == flows::Trouble::Moved) {
            ui.radio_value(&mut q.how, Mend::Follow, t("arch.mend_follow", "Have them go along with their connection"));
        }
        ui.radio_value(&mut q.how, Mend::Leave, t("arch.mend_leave", "Leave them, to be mended later"));
        ui.radio_value(&mut q.how, Mend::Remove, t("arch.mend_remove", "Take these steps out"));
        ui.add_space(6.0);
        let mut keep = true;
        ui.horizontal(|ui| {
            if first_button(ui, t("arch.do_it", "Do it"), vec2(90.0, 28.0)).clicked() {
                keep = false;
                let mut commands = q.commands.clone();
                if let Ok(after) = tried(&m, &commands, now_ms()) {
                    commands.extend(flows::mended(&m, &after, &q.harms, q.how));
                }
                self.carry_out(&q.label, commands);
            }
            keep &= !ui.button(t("buttons.cancel", "Cancel")).clicked();
        });
        keep
    }
}
