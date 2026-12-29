//! The window that gives a part of the model to others, as a file of one of several formats.

use super::inspector::{Picked, parent_name, pick, search_pick};
use super::{App, ArchitectureDialog};
use crate::app::{Ask, Dialog};
use crate::architecture::{Export, Id, Kind, Model, ObjectKind, Scope, as_drawing, connections_csv, dependencies_json, objects_csv};
use crate::lang::{fill, t, visual};
use crate::model::now_ms;
use crate::ui::{BAD, first_button};
use egui::{RichText, Ui, vec2};
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Format {
    Model,
    Objects,
    Connections,
    Dependencies,
    Drawing,
}

impl Format {
    pub const ALL: &[Format] = &[Format::Model, Format::Objects, Format::Connections, Format::Dependencies, Format::Drawing];

    pub fn name(self) -> &'static str {
        match self {
            Format::Model => t("arch.format_model", "Model (JSON)"),
            Format::Objects => t("arch.format_objects", "Table of objects (CSV)"),
            Format::Connections => t("arch.format_connections", "Table of connections (CSV)"),
            Format::Dependencies => t("arch.format_dependencies", "Dependencies (JSON)"),
            Format::Drawing => t("arch.format_drawing", "Drawing (Excalidraw)"),
        }
    }

    pub fn ending(self) -> &'static str {
        match self {
            Format::Model | Format::Dependencies => "json",
            Format::Objects | Format::Connections => "csv",
            Format::Drawing => "excalidraw",
        }
    }

    /// Whether a scope can be had in this format. If it can't, that's said, and nothing larger is given instead.
    pub fn fits(self, s: &Scope) -> bool {
        match (self, s) {
            (Format::Drawing, s) => matches!(s, Scope::Diagram(_)),
            _ => true,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum What {
    Landscape,
    Domain,
    Object,
    Diagram,
    Flow,
}

#[derive(Clone, Debug)]
pub struct Giving {
    pub scope: Scope,
    pub format: Format,
    /// Leave out what could be private.
    pub redact: bool,
    pub problem: Option<String>,
}

fn what(s: &Scope) -> (What, Option<&Id>) {
    match s {
        Scope::Landscape => (What::Landscape, None),
        Scope::Domain(i) => (What::Domain, Some(i)),
        Scope::Object(i) => (What::Object, Some(i)),
        Scope::Diagram(i) => (What::Diagram, Some(i)),
        Scope::Flow(i) => (What::Flow, Some(i)),
    }
}

/// What a scope is called.
pub(super) fn scope_name(m: &Model, s: &Scope) -> String {
    match what(s) {
        (What::Landscape, _) => m.landscape.name.clone(),
        (What::Domain, Some(i)) => m.name_of(Kind::Domain, i),
        (What::Object, Some(i)) => m.name_of(Kind::Object, i),
        (What::Diagram, Some(i)) => m.name_of(Kind::Diagram, i),
        (_, i) => m.name_of(Kind::Flow, i.map_or("", |i| i)),
    }
}

impl App {
    /// Asks what's to be exported, and how. Without a scope it's the diagram in front, or else all of it.
    pub fn ask_give(&mut self, scope: Option<Scope>, format: Option<Format>) {
        self.settle();
        let here = self.arch.as_ref().and_then(|v| v.diagram.clone()).filter(|_| self.page().is_none());
        let scope = scope.or(here.map(Scope::Diagram)).unwrap_or(Scope::Landscape);
        let format = format.unwrap_or(Format::Model);
        self.dialog = Some(Dialog::Architecture(ArchitectureDialog::Give(Giving { scope, format, redact: true, problem: None })));
    }

    /// What goes into the file, or why there's none.
    pub fn given(&self, g: &Giving) -> Result<Vec<u8>, String> {
        let s = self.session().ok_or("no project is open")?;
        let (m, graph) = (s.model(), s.graph());
        let no_such = || t("arch.no_scope", "This isn't in the model any more.").to_string();
        if !g.format.fits(&g.scope) {
            return Err(t("arch.cant_give", "This format can't have this. Choose another one of the two.").into());
        }
        let text = match g.format {
            Format::Model => {
                let e = Export { model: m, project: &s.project().id, revision: s.revision(), scope: g.scope.clone(), redact: g.redact, time: now_ms() };
                serde_json::to_string_pretty(&e.run().ok_or_else(no_such)?).map_err(|e| e.to_string())?
            }
            Format::Objects => objects_csv(m, graph, &g.scope, g.redact).ok_or_else(no_such)?,
            Format::Connections => connections_csv(m, graph, &g.scope, g.redact).ok_or_else(no_such)?,
            Format::Dependencies => {
                serde_json::to_string_pretty(&dependencies_json(m, graph, &g.scope).ok_or_else(no_such)?).map_err(|e| e.to_string())?
            }
            Format::Drawing => {
                let Scope::Diagram(d) = &g.scope else { return Err(no_such()) };
                let d = m.diagrams.get(d).ok_or_else(no_such)?;
                as_drawing(m, d, &s.project().files, &s.project().id, !g.redact).to_file()
            }
        };
        Ok(text.into_bytes())
    }

    /// Writes it to the file that was chosen.
    pub(crate) fn give_to(&mut self, ctx: &egui::Context, path: &Path) {
        let Some(Dialog::Architecture(ArchitectureDialog::Give(g))) = &self.dialog else { return };
        let g = g.clone();
        let done = self.given(&g).and_then(|b| crate::app::write_file(path, &b).map_err(|e| e.to_string()));
        match done {
            Ok(()) => {
                self.dialog = None;
                self.say(ctx, fill("arch.given", "Saved {name}", &[("name", &crate::app::file_name(path))]));
            }
            Err(e) => {
                if let Some(Dialog::Architecture(ArchitectureDialog::Give(g))) = &mut self.dialog {
                    g.problem = Some(e);
                }
            }
        }
    }

    /// The name of the file to begin with.
    pub(crate) fn given_name(&self) -> (String, &'static str) {
        let Some(Dialog::Architecture(ArchitectureDialog::Give(g))) = &self.dialog else { return ("export".into(), "json") };
        let name = self.session().map(|s| scope_name(s.model(), &g.scope)).unwrap_or_default();
        let name: String = name.chars().map(|c| if c.is_control() || "/\\:*?\"<>|".contains(c) { '-' } else { c }).collect();
        let more = match g.format {
            Format::Objects => " objects",
            Format::Connections => " connections",
            Format::Dependencies => " dependencies",
            _ => "",
        };
        (format!("{name}{more}"), g.format.ending())
    }

    /// Returns whether it stays open.
    pub(super) fn give_dialog(&mut self, ui: &mut Ui, g: &mut Giving) -> bool {
        ui.set_width(440.0);
        ui.heading(t("arch.export", "Export"));
        let Some(m) = self.session().map(|s| s.model().clone()) else { return false };
        ui.add_space(2.0);
        ui.label(RichText::new(t("arch.export_what", "What")).size(12.0));
        let (now, id) = what(&g.scope);
        let mut kinds = vec![
            (What::Landscape, t("arch.whole_landscape", "The whole landscape").to_string()),
            (What::Domain, t("arch.one_domain", "A domain").into()),
            (What::Object, t("arch.one_object_only", "An object with what's in it").into()),
        ];
        if !m.diagrams.is_empty() {
            kinds.push((What::Diagram, t("arch.one_diagram", "A diagram").into()));
        }
        if !m.flows.is_empty() {
            kinds.push((What::Flow, t("arch.one_flow", "A flow").into()));
        }
        let list = |w: What| -> Vec<(Id, String)> {
            match w {
                What::Landscape => vec![],
                What::Domain => m.domains.values().map(|d| (d.id.clone(), d.name.clone())).collect(),
                What::Object => {
                    let fits = m.objects.values().filter(|o| !matches!(o.kind, ObjectKind::Root | ObjectKind::Group));
                    fits.map(|o| (o.id.clone(), parent_name(&m, o))).collect()
                }
                What::Diagram => m.diagrams.values().map(|d| (d.id.clone(), d.name.clone())).collect(),
                What::Flow => m.flows.values().map(|f| (f.id.clone(), f.name.clone())).collect(),
            }
        };
        let make = |w: What, i: Id| match w {
            What::Landscape => Scope::Landscape,
            What::Domain => Scope::Domain(i),
            What::Object => Scope::Object(i),
            What::Diagram => Scope::Diagram(i),
            What::Flow => Scope::Flow(i),
        };
        let id = id.cloned();
        if let Some(w) = pick(ui, "give what", t("arch.export_what", "What"), &now, &kinds) {
            let mut l = list(w);
            l.sort_by(|a, b| a.1.to_lowercase().cmp(&b.1.to_lowercase()));
            g.scope = make(w, l.first().map(|l| l.0.clone()).unwrap_or_default());
            g.problem = None;
        } else if now != What::Landscape
            && let Some(Picked::One(i)) = search_pick(ui, "give which", t("arch.which_one", "Which one"), id.as_ref(), "", list(now), false)
        {
            g.scope = make(now, i);
            g.problem = None;
        }
        ui.add_space(4.0);
        ui.label(RichText::new(t("arch.export_as", "As")).size(12.0));
        for f in Format::ALL {
            let fits = f.fits(&g.scope);
            let r = ui.add_enabled(fits, egui::RadioButton::new(g.format == *f, f.name()));
            let r = if fits { r } else { r.on_disabled_hover_text(t("arch.not_of_this", "This format can't have this")) };
            if r.clicked() {
                g.format = *f;
                g.problem = None;
            }
        }
        ui.add_space(4.0);
        if g.format == Format::Drawing {
            let mut marks = !g.redact;
            ui.checkbox(&mut marks, t("arch.keep_marks", "Have this project know its objects again"));
            g.redact = !marks;
            let about = t("arch.drawing_about", "What's meant is lost: elsewhere these are only shapes, arrows and texts.");
            ui.label(RichText::new(about).size(12.0).weak());
        } else if g.format != Format::Dependencies {
            ui.checkbox(&mut g.redact, t("arch.redact", "Leave out what could be private"));
            let about = t("arch.redact_about", "Local paths, mail addresses and links with keys. Drawn sketches, pictures and decisions never go along.");
            ui.label(RichText::new(about).size(12.0).weak());
        }
        if let Some(p) = &g.problem {
            ui.colored_label(BAD, visual(p));
        }
        ui.add_space(6.0);
        let mut keep = true;
        ui.horizontal(|ui| {
            let ready = g.format.fits(&g.scope);
            if ui.add_enabled_ui(ready, |ui| first_button(ui, t("arch.save_as_file", "Save…"), vec2(90.0, 28.0)).clicked()).inner {
                // it's made first, so that there's something to save
                match self.given(g) {
                    Ok(_) => self.ask = Some(Ask::Give),
                    Err(e) => g.problem = Some(e),
                }
            }
            if g.format != Format::Drawing && ui.add_enabled(ready, egui::Button::new(t("arch.copy", "Copy"))).clicked() {
                match self.given(g) {
                    Ok(b) => {
                        ui.ctx().copy_text(String::from_utf8_lossy(&b).trim_start_matches('\u{feff}').into());
                        self.tell(t("arch.copied", "It's on the clipboard"));
                    }
                    Err(e) => g.problem = Some(e),
                }
            }
            keep &= !ui.button(t("buttons.cancel", "Cancel")).clicked();
        });
        keep
    }
}
