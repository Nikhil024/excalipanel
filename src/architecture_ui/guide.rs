//! Help for the first time: an example to look at, and a short list of things to try. Both can be left out.

use super::{App, kind_word};
use crate::architecture::{Diagram, ObjectKind, Project, Session};
use crate::icons;
use crate::lang::t;
use crate::model::{new_id, now_ms};
use crate::ui::{accent, icon_button};
use egui::{Rect, RichText, Sense, Ui, vec2};
use std::collections::HashSet;

/// A small shop, on four diagrams.
const EXAMPLE: &str = include_str!("../../assets/architecture/checkout.excalipanel");

/// The example, with ids of its own each time.
pub fn example() -> Project {
    let p = Project::parse(EXAMPLE).expect("it's tested");
    let name = p.model.landscape.name.clone();
    p.duplicate(&name, &mut new_id, now_ms())
}

/// What people call a kind elsewhere.
pub(super) fn also_known_as(k: ObjectKind) -> &'static str {
    match k {
        ObjectKind::Actor => t("arch.also_actor", "A person or a role that uses something"),
        ObjectKind::System => t("arch.also_system", "A software system as a whole"),
        ObjectKind::App => t("arch.also_app", "Something that runs: a service, website or job. C4 calls it a container"),
        ObjectKind::Store => t("arch.also_store", "Something that keeps data: a database, queue or bucket"),
        ObjectKind::Component => t("arch.also_component", "A part of an app: a module or a package"),
        ObjectKind::Group => t("arch.also_group", "A frame around things that belong together: a region or a cluster"),
        ObjectKind::Code => t("arch.also_code", "A class, a function, a table or the like"),
        ObjectKind::Node => t("arch.also_node", "Where something runs: a cloud, a cluster or a server. Others can be in it"),
        ObjectKind::Infrastructure => t("arch.also_infrastructure", "What's needed to run things: a load balancer, a firewall or DNS"),
        ObjectKind::Instance => t("arch.also_instance", "An app, a store or a system as it runs on a node"),
        ObjectKind::Root => kind_word(k),
    }
}

/// The things to try, and which were done.
pub(super) fn steps(s: &Session) -> [(&'static str, bool); 5] {
    let m = s.model();
    // this is for each frame, so it ends at the first one that's on two
    let mut on: HashSet<&str> = HashSet::new();
    let twice = m.diagrams.values().flat_map(|d: &std::sync::Arc<Diagram>| d.placements.values()).any(|p| !on.insert(&p.object));
    [
        (t("arch.try_object", "Add an object"), m.objects.values().any(|o| o.kind != ObjectKind::Root)),
        (t("arch.try_connection", "Connect two of them"), !m.connections.is_empty()),
        (t("arch.try_reuse", "Show one on a second diagram"), twice),
        (t("arch.try_inside", "Go into a system"), m.diagrams.values().any(|d| d.level.depth() > 0)),
        (t("arch.try_save", "Save it"), s.path.is_some() || s.mirror().is_some()),
    ]
}

impl App {
    /// Opens an example of its own, to be changed at will.
    pub fn open_example(&mut self) {
        self.settle();
        self.show_project(Session::new(example()));
    }

    /// How much room the first steps take. Once all were done only their number is there.
    pub(super) fn first_steps_height(&self) -> f32 {
        match self.session().filter(|_| !self.prefs.skip_first_steps).map(steps) {
            None => 0.0,
            Some(all) if all.iter().all(|s| s.1) => 42.0,
            Some(_) => 152.0,
        }
    }

    /// The list at the bottom of the panel, until all of it was done or it's sent away.
    pub(super) fn first_steps(&mut self, ui: &mut Ui) {
        if self.prefs.skip_first_steps {
            return;
        }
        let Some(all) = self.session().map(steps) else { return };
        ui.separator();
        let done = all.iter().filter(|s| s.1).count();
        ui.horizontal(|ui| {
            ui.label(RichText::new(t("arch.first_steps", "First steps")).size(13.0).strong());
            ui.label(RichText::new(format!("{done}/{}", all.len())).size(12.0).weak());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if icon_button(ui, icons::CLOSE, t("arch.skip", "Don't show these"), false, true, 22.0, "").clicked() {
                    self.prefs.skip_first_steps = true;
                    self.save_preferences();
                }
            });
        });
        if done == all.len() {
            return;
        }
        ui.spacing_mut().item_spacing.y = 2.0;
        for (what, done) in all {
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(18.0, 20.0), Sense::hover());
                let r = Rect::from_center_size(r.center(), vec2(14.0, 14.0));
                if done {
                    icons::paint(ui.painter(), r, icons::TICK, accent(ui.visuals().dark_mode), 1.6);
                } else {
                    ui.painter().circle_stroke(r.center(), 5.0, egui::Stroke::new(1.2, ui.visuals().weak_text_color()));
                }
                let text = RichText::new(what).size(13.0);
                ui.label(if done { text.weak() } else { text });
            });
        }
    }
}
