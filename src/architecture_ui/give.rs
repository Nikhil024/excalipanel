//! The window that gives a part of the model to others, as a file of one of several formats.

use super::inspector::{Picked, parent_name, pick, search_pick};
use super::{App, ArchitectureDialog};
use crate::app::{Ask, Dialog};
use crate::architecture::overlay::Overlay;
use crate::architecture::{foreign, hand};
use crate::architecture::dynamic::{self, Told};
use crate::architecture::picture::{self, Look, Shown};
use crate::architecture::{flow_text, flows, mermaid_dynamic, mermaid_of, report, report_pdf};
use crate::architecture::{DraftStatus, Export, Graph, Id, Kind, Model, ObjectKind, Scope, Session, Showing, as_drawing, channels_csv, connections_csv, contracts_csv, dependencies_json, objects_csv_at};
use crate::export::Paper;
use crate::lang::{fill, t, visual};
use crate::model::now_ms;
use crate::ui::{bad, first_button};
use egui::{RichText, Ui, vec2};
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Format {
    Model,
    Objects,
    Connections,
    Contracts,
    Channels,
    Dependencies,
    Drawing,
    Svg,
    Png,
    Markdown,
    Html,
    Llms,
    Pdf,
    /// The code of a diagram.
    Mermaid,
    /// The whole model as a text to go on with by hand.
    ByHand,
    Structurizr,
}

/// What formats are for.
const GROUPS: [(&str, &str, &[Format]); 3] = [
    ("arch.for_reading", "To read", &[Format::Pdf, Format::Html, Format::Markdown, Format::Llms]),
    ("arch.for_showing", "As a picture", &[Format::Png, Format::Svg, Format::Drawing]),
    ("arch.for_programs", "For other programs", &[Format::ByHand, Format::Model, Format::Structurizr, Format::Objects, Format::Connections, Format::Contracts, Format::Channels, Format::Dependencies, Format::Mermaid]),
];

impl Format {
    pub const ALL: &[Format] = &[
        Format::Model,
        Format::Objects,
        Format::Connections,
        Format::Contracts,
        Format::Channels,
        Format::Dependencies,
        Format::Drawing,
        Format::Svg,
        Format::Png,
        Format::Markdown,
        Format::Html,
        Format::Llms,
        Format::Pdf,
        Format::Mermaid,
        Format::ByHand,
        Format::Structurizr,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Format::Model => t("arch.format_model", "Model (JSON)"),
            Format::Objects => t("arch.format_objects", "Table of objects (CSV)"),
            Format::Connections => t("arch.format_connections", "Table of connections (CSV)"),
            Format::Contracts => t("arch.format_contracts", "Table of contracts (CSV)"),
            Format::Channels => t("arch.format_channels", "Table of channels (CSV)"),
            Format::Dependencies => t("arch.format_dependencies", "Dependencies (JSON)"),
            Format::Drawing => t("arch.format_drawing", "Drawing (Excalidraw)"),
            Format::Svg => t("arch.format_svg", "SVG, sharp at any size"),
            Format::Png => t("arch.format_png", "PNG"),
            Format::Markdown => t("arch.format_markdown", "Markdown"),
            Format::Html => t("arch.format_html", "Web page (HTML)"),
            Format::Llms => t("arch.format_llms", "For language models (llms.txt)"),
            Format::Pdf => t("arch.format_pdf", "PDF"),
            Format::Mermaid => t("arch.format_mermaid", "Mermaid (C4)"),
            Format::ByHand => t("arch.format_by_hand", "Model by hand (YAML)"),
            Format::Structurizr => t("arch.format_structurizr", "Structurizr DSL"),
        }
    }

    pub fn ending(self) -> &'static str {
        match self {
            Format::Model | Format::Dependencies => "json",
            Format::Objects | Format::Connections | Format::Contracts | Format::Channels => "csv",
            Format::Drawing => "excalidraw",
            Format::Svg => "svg",
            Format::Png => "png",
            Format::Markdown => "md",
            Format::Html => "html",
            Format::Llms => "txt",
            Format::Pdf => "pdf",
            Format::Mermaid => "mmd",
            Format::ByHand => "yaml",
            Format::Structurizr => "dsl",
        }
    }

    /// Whether a scope can be had in this format. If it can't, that's said, and nothing larger is given instead.
    pub fn fits(self, s: &Scope) -> bool {
        match (self, s) {
            (Format::Drawing, s) => matches!(s, Scope::Diagram(_)),
            // a part of it would look as if the rest were gone
            (Format::ByHand | Format::Structurizr, s) => matches!(s, Scope::Landscape),
            // a flow is shown on its diagram
            (Format::Svg | Format::Png | Format::Mermaid, s) => matches!(s, Scope::Diagram(_) | Scope::Flow(_)),
            _ => true,
        }
    }

    fn is_picture(self) -> bool {
        matches!(self, Format::Svg | Format::Png)
    }

    fn is_text(self) -> bool {
        !matches!(self, Format::Png | Format::Pdf | Format::Drawing)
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
    /// How it is now, or a version or proposal. Whatever is looked at meanwhile, only this is given.
    pub from: Showing,
    pub scope: Scope,
    pub format: Format,
    /// Leave out what could be private.
    pub redact: bool,
    pub problem: Option<String>,
    pub look: Look,
    /// As the diagram is filtered now.
    pub filtered: bool,
    /// Only the way through a flow over this path.
    pub path: Option<Id>,
    /// Whether a flow is shown on its diagram or as one of its own.
    pub told: Told,
    /// Whether a key goes along if the diagram has none.
    pub key: bool,
    /// Whether pages lie on their long side.
    pub landscape: bool,
    pub paper: Paper,
    /// Whether what's to read also has what was found in how things are put together.
    pub findings: bool,
    /// Whether a report has the memories about it too.
    pub memories: bool,
    /// Whether each thing has its id beside its name.
    pub ids: bool,
}

impl Giving {
    pub fn new(scope: Scope, format: Format) -> Giving {
        Giving { from: Showing::Current, scope, format, redact: true, problem: None, look: Look::default(), filtered: false, path: None, told: Told::OnDiagram, key: false, landscape: false, paper: Paper::A4, findings: false, memories: false, ids: false }
    }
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

/// Which version or proposal something is of, and its revision, in words that go along with it.
pub fn source_label(s: &Session, from: &Showing) -> Option<String> {
    let name = |n: &str| n.split_whitespace().collect::<Vec<_>>().join(" ");
    Some(match from {
        Showing::Current => format!("Revision {}", s.project().revision),
        Showing::Version(id) => {
            let v = s.version(id)?;
            let day = chrono::DateTime::from_timestamp_millis(v.time).map_or(String::new(), |d| d.with_timezone(&chrono::Local).format(", %Y-%m-%d").to_string());
            format!("Version “{}”, revision {}{day}", name(&v.name), v.revision)
        }
        Showing::Draft(id) => {
            let d = s.draft(id)?;
            let word = match d.status {
                DraftStatus::InProgress => "Proposal",
                DraftStatus::Merged => "Merged proposal",
                DraftStatus::Archived => "Archived proposal",
            };
            format!("{word} “{}”, revision {} from revision {}", name(&d.name), d.revision, d.base_revision)
        }
        Showing::Base(id) => {
            let d = s.draft(id)?;
            format!("Before the proposal “{}”, revision {}", name(&d.name), d.base_revision)
        }
    })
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
        if !self.may("export") {
            return self.tell_no_right();
        }
        self.settle();
        let here = self.arch.as_ref().and_then(|v| v.diagram.clone()).filter(|_| self.page().is_none());
        let scope = scope.or(here.map(Scope::Diagram)).unwrap_or(Scope::Landscape);
        let first = if matches!(scope, Scope::Diagram(_) | Scope::Flow(_)) { Format::Png } else { Format::Pdf };
        let mut g = Giving::new(scope, format.unwrap_or(first));
        g.filtered = !self.architecture.filters.overlay.is_empty();
        g.look.dark = self.prefs.dark;
        g.from = self.session().map(|s| s.showing().clone()).unwrap_or_default();
        self.dialog = Some(Dialog::Architecture(ArchitectureDialog::Give(g)));
    }

    /// What goes into the file, or why there's none.
    pub fn given(&self, g: &Giving) -> Result<Vec<u8>, String> {
        let s = self.session().ok_or("no project is open")?;
        // what isn't there any more is never replaced by how things are now
        let gone = || t("arch.no_source", "This version or proposal isn't there any more.").to_string();
        let (m, label) = (s.model_of(&g.from).ok_or_else(gone)?, source_label(s, &g.from).ok_or_else(gone)?);
        let label = if g.redact { crate::architecture::redacted(&label) } else { label };
        let other = g.from != Showing::Current;
        let revision = match &g.from {
            Showing::Current => s.project().revision,
            Showing::Version(i) => s.version(i).map_or(0, |v| v.revision),
            Showing::Draft(i) => s.draft(i).map_or(0, |d| d.revision),
            Showing::Base(i) => s.draft(i).map_or(0, |d| d.base_revision),
        };
        let graph = &Graph::new(m);
        let no_such = || t("arch.no_scope", "This isn't in the model any more.").to_string();
        if !g.format.fits(&g.scope) {
            return Err(t("arch.cant_give", "This format can't have this. Choose another one of the two.").into());
        }
        let picture = |shown: &Shown| -> Result<crate::model::Scene, String> {
            let on = match &g.scope {
                Scope::Flow(f) => m.flows.get(f).map(|f| f.diagram.clone()),
                Scope::Diagram(d) => Some(d.clone()),
                _ => None,
            };
            let d = on.and_then(|d| m.diagrams.get(&d)).ok_or_else(no_such)?;
            let own = if let Scope::Flow(f) = &g.scope { m.flows.get(f).and_then(|f| dynamic::told(m, f, g.told, &s.project().files)) } else { None };
            let mut made = own.unwrap_or_else(|| picture::picture(m, d, &s.project().files, shown));
            if other {
                picture::caption(&mut made, &label);
            }
            Ok(made)
        };
        let shown = Shown {
            overlay: if g.filtered { self.architecture.filters.overlay.clone() } else { Overlay::default() },
            flow: if let Scope::Flow(f) = &g.scope { Some(f.clone()) } else { None },
            path: g.path.clone(),
            key: g.key,
            keep_marks: false,
            project: s.project().id.clone(),
        };
        let too_large = |e: String| if e == picture::TOO_LARGE { t("arch.too_large", "The picture would be too large. Choose a smaller width.").to_string() } else { e };
        let report = || {
            let mut r = report::report(m, graph, &g.scope, g.redact).ok_or_else(no_such)?;
            r.source = label.clone();
            if g.findings {
                r.add_findings(m, graph, &g.scope);
            }
            if g.memories {
                let noted = self.shared().and_then(|x| x.beside.memories.as_ref()).map_or(&s.project().memories[..], |l| &l[..]);
                let part = (g.scope != Scope::Landscape).then(|| crate::architecture::select(m, &g.scope).map(|s| s.objects).unwrap_or_default());
                r.sections.extend(crate::architecture::memory::chapter(m, graph, noted, part.as_ref(), g.redact, crate::model::now_ms()));
            }
            Ok::<_, String>(r)
        };
        // a comment in both of these
        let head = if other { format!("# {}\n", label.split_whitespace().collect::<Vec<_>>().join(" ")) } else { String::new() };
        let text = match g.format {
            Format::ByHand => head + &hand::write(m, hand::Ways { ids: g.ids, without_places: false, redact: g.redact }).text,
            Format::Structurizr => head + &foreign::structurizr(m, graph, g.redact).0,
            Format::Png => return picture::png(&picture(&shown)?, &g.look).map_err(too_large),
            Format::Svg => picture::svg(&picture(&shown)?, &g.look).map_err(too_large)?,
            Format::Pdf => return Ok(report_pdf::pdf(&report()?, m, &s.project().files, g.paper, g.landscape)),
            Format::Markdown => report()?.markdown(),
            Format::Html => report()?.html(m, &s.project().files),
            Format::Llms => report()?.llms(),
            Format::Mermaid => match &g.scope {
                Scope::Diagram(d) => mermaid_of(m, m.diagrams.get(d).ok_or_else(no_such)?),
                Scope::Flow(f) => {
                    let f = m.flows.get(f).ok_or_else(no_such)?;
                    if g.told == Told::Sequence { flow_text::mermaid(m, f) } else { mermaid_dynamic(m, f) }
                }
                _ => return Err(no_such()),
            },
            Format::Model => {
                let e = Export { model: m, project: &s.project().id, revision, label: if other { label.clone() } else { String::new() }, scope: g.scope.clone(), redact: g.redact, time: now_ms() };
                serde_json::to_string_pretty(&e.run().ok_or_else(no_such)?).map_err(|e| e.to_string())?
            }
            Format::Objects => objects_csv_at(m, graph, &g.scope, g.redact, self.address_of().as_deref()).ok_or_else(no_such)?,
            Format::Connections => connections_csv(m, graph, &g.scope, g.redact).ok_or_else(no_such)?,
            Format::Contracts => contracts_csv(m, &g.scope, g.redact).ok_or_else(no_such)?,
            Format::Channels => channels_csv(m, &g.scope, g.redact).ok_or_else(no_such)?,
            Format::Dependencies => {
                let mut v = dependencies_json(m, graph, &g.scope, g.redact).ok_or_else(no_such)?;
                v["source"] = serde_json::json!({ "revision": revision, "label": label });
                serde_json::to_string_pretty(&v).map_err(|e| e.to_string())?
            }
            Format::Drawing => {
                let Scope::Diagram(d) = &g.scope else { return Err(no_such()) };
                let d = m.diagrams.get(d).ok_or_else(no_such)?;
                let mut made = as_drawing(m, d, &s.project().files, &s.project().id, !g.redact);
                if other {
                    picture::caption(&mut made, &label);
                }
                made.to_file()
            }
        };
        Ok(text.into_bytes())
    }

    /// Whether there'd be a file. A long report isn't made only to know that.
    fn can_give(&self, g: &Giving) -> Result<(), String> {
        let there = self.session().and_then(|s| s.model_of(&g.from)).is_some_and(|m| crate::architecture::select(m, &g.scope).is_some());
        if g.format.is_picture() || !there { self.given(g).map(drop) } else { Ok(()) }
    }

    /// Writes it to the file that was chosen.
    pub(crate) fn give_to(&mut self, ctx: &egui::Context, path: &Path) {
        let Some(Dialog::Architecture(ArchitectureDialog::Give(g))) = &self.dialog else { return };
        let g = g.clone();
        let done = self.given(&g).and_then(|b| crate::app::write_file(path, &b).map_err(|e| e.to_string()));
        match done {
            Ok(()) => {
                self.dialog = None;
                let mut said = fill("arch.given", "Saved {name}", &[("name", &crate::app::file_name(path))]);
                let left = self.left_out_of(&g);
                if !left.is_empty() {
                    said = format!("{said}. {}", fill("arch.given_without", "There was no place for: {what}", &[("what", &left)]));
                }
                self.say(ctx, said);
            }
            Err(e) => {
                if let Some(Dialog::Architecture(ArchitectureDialog::Give(g))) = &mut self.dialog {
                    g.problem = Some(e);
                }
            }
        }
    }

    /// What a text of the whole model has no place for.
    fn left_out_of(&self, g: &Giving) -> String {
        let Some(m) = self.session().and_then(|s| s.model_of(&g.from)) else { return String::new() };
        let left = match g.format {
            Format::ByHand => hand::write(m, hand::Ways { ids: g.ids, without_places: false, redact: g.redact }).omitted,
            Format::Structurizr => foreign::structurizr(m, &Graph::new(m), g.redact).1,
            _ => vec![],
        };
        left.iter().map(|(w, n)| format!("{w} ({n})")).collect::<Vec<_>>().join(", ")
    }

    /// The name of the file to begin with.
    pub(crate) fn given_name(&self) -> (String, &'static str) {
        let Some(Dialog::Architecture(ArchitectureDialog::Give(g))) = &self.dialog else { return ("export".into(), "json") };
        let of = |s: &Session| {
            let name = super::told::told_name(&scope_name(s.model_of(&g.from)?, &g.scope), if matches!(g.scope, Scope::Flow(_)) && (g.format.is_picture() || g.format == Format::Mermaid) { g.told } else { Told::OnDiagram });
            // a table has no room for it in itself
            let label = source_label(s, &g.from)?;
            let label = if g.redact { crate::architecture::redacted(&label) } else { label };
            Some(if g.from == Showing::Current { name } else { format!("{name} ({label})") })
        };
        let name = self.session().and_then(of).unwrap_or_default();
        let name: String = name.chars().map(|c| if c.is_control() || "/\\:*?\"<>|".contains(c) { '-' } else { c }).collect();
        let more = match g.format {
            Format::Objects => " objects",
            Format::Connections => " connections",
            Format::Dependencies => " dependencies",
            _ => "",
        };
        (format!("{name}{more}"), g.format.ending())
    }

    /// Has the window that's open be about one way to show a flow.
    pub(super) fn give_told(&mut self, how: Told) {
        if let Some(Dialog::Architecture(ArchitectureDialog::Give(g))) = &mut self.dialog {
            g.told = how;
        }
    }

    /// How a flow is shown.
    fn told_choice(&self, ui: &mut Ui, g: &mut Giving, on_diagram: bool) {
        if !matches!(g.scope, Scope::Flow(_)) {
            return;
        }
        if !on_diagram && g.told == Told::OnDiagram {
            g.told = Told::Dynamic;
        }
        ui.horizontal(|ui| {
            for h in [Told::OnDiagram, Told::Dynamic, Told::Sequence].into_iter().filter(|h| on_diagram || *h != Told::OnDiagram) {
                ui.radio_value(&mut g.told, h, super::told::told_word(h));
            }
        });
    }

    fn picture_choices(&mut self, ui: &mut Ui, m: &Model, g: &mut Giving) {
        self.told_choice(ui, g, true);
        let on_diagram = !matches!(g.scope, Scope::Flow(_)) || g.told == Told::OnDiagram;
        ui.horizontal(|ui| {
            for (dark, label) in [(false, t("arch.light", "Light")), (true, t("arch.dark", "Dark"))] {
                ui.radio_value(&mut g.look.dark, dark, label);
            }
            ui.add_space(12.0);
            ui.checkbox(&mut g.look.background, t("arch.background", "Background"));
            ui.add_space(12.0);
            let label = ui.label(t("arch.width_in_pixels", "Width in pixels"));
            let r = ui.add(egui::DragValue::new(&mut g.look.width).range(16.0..=100_000.0).speed(10.0).fixed_decimals(0)).labelled_by(label.id);
            if r.changed() {
                g.problem = None;
            }
        });
        let filters = !self.architecture.filters.overlay.is_empty();
        g.filtered &= filters;
        if on_diagram {
            ui.horizontal(|ui| {
                ui.add_enabled(filters, egui::Checkbox::new(&mut g.filtered, t("arch.as_filtered", "As it's filtered now")));
                ui.add_space(12.0);
                ui.checkbox(&mut g.key, t("arch.with_key", "With a key")).on_hover_text(t("arch.with_key_about", "What the shapes, colours and lines mean. A diagram that has a key always takes it along."));
            });
        }
        if let Scope::Flow(f) = &g.scope
            && on_diagram
            && let Some(f) = m.flows.get(f)
        {
            let numbers = flows::numbers(&f.steps);
            let choices = flows::all(&f.steps).into_iter().filter(|s| matches!(s.kind, crate::architecture::StepKind::Alternate { .. })).flat_map(|s| s.paths());
            let mut all = vec![(None, t("arch.all_paths", "All paths").to_string())];
            all.extend(choices.map(|p| (Some(p.id.clone()), visual(&format!("{} {}", numbers[&p.id], p.name)))));
            g.path = g.path.take().filter(|p| all.iter().any(|a| a.0.as_ref() == Some(p)));
            ui.horizontal(|ui| {
                ui.label(t("arch.path_shown", "Way through it"));
                ui.set_max_width(260.0);
                if let Some(p) = pick(ui, "give path", t("arch.path_shown", "Way through it"), &g.path.clone(), &all) {
                    g.path = p;
                }
            });
        }
        ui.checkbox(&mut g.look.editable, t("arch.editable_picture", "Put the drawing in it, to go on with it in Excalidraw"));
        let about = match g.look.editable {
            true => t("arch.editable_about", "Whoever gets it can read all that's in the drawing. What's hidden isn't in there."),
            false => t("arch.not_editable_about", "It's only a picture. No names of anything are in it as text, and nothing about the project."),
        };
        ui.label(RichText::new(about).size(12.0).weak());
    }

    /// Returns whether it stays open.
    pub(super) fn give_dialog(&mut self, ui: &mut Ui, g: &mut Giving) -> bool {
        ui.set_width(560.0);
        ui.heading(t("arch.export", "Export"));
        ui.add_space(2.0);
        let Some(s) = self.session() else { return false };
        let all = super::history::states(s, &g.from);
        if all.len() > 1 {
            ui.label(RichText::new(t("arch.export_from", "From")).size(12.0));
            if let Some(f) = pick(ui, "give from", t("arch.export_from", "From"), &g.from.clone(), &all) {
                // something that isn't in there can't be had from there
                let there = self.session().and_then(|s| s.model_of(&f)).is_some_and(|m| crate::architecture::select(m, &g.scope).is_some());
                if !there {
                    g.scope = Scope::Landscape;
                }
                (g.from, g.problem) = (f, None);
            }
        }
        let Some(m) = self.session().and_then(|s| s.model_of(&g.from)).cloned() else {
            ui.colored_label(bad(ui), t("arch.no_source", "This version or proposal isn't there any more."));
            return !ui.button(t("buttons.cancel", "Cancel")).clicked();
        };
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
            l.sort_by_key(|a| a.1.to_lowercase());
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
        ui.horizontal_top(|ui| {
            for (key, english, formats) in GROUPS {
                ui.vertical(|ui| {
                    ui.set_width(180.0);
                    ui.label(RichText::new(t(key, english)).size(12.0).weak());
                    for f in formats {
                        let fits = f.fits(&g.scope);
                        let r = ui.add_enabled(fits, egui::RadioButton::new(g.format == *f, f.name()));
                        let r = if fits { r } else { r.on_disabled_hover_text(t("arch.not_of_this", "This format can't have this")) };
                        if r.clicked() {
                            g.format = *f;
                            g.problem = None;
                        }
                    }
                });
            }
        });
        ui.add_space(6.0);
        ui.separator();
        if g.format.is_picture() {
            self.picture_choices(ui, &m, g);
        } else if g.format == Format::Pdf {
            ui.horizontal(|ui| {
                for (on, label) in [(false, t("arch.upright", "Upright")), (true, t("arch.on_its_side", "On its side"))] {
                    ui.radio_value(&mut g.landscape, on, label);
                }
                ui.add_space(12.0);
                ui.scope(|ui| {
                    ui.set_max_width(110.0);
                    let all = [(Paper::A4, "A4"), (Paper::A3, "A3"), (Paper::Letter, "Letter"), (Paper::Legal, "Legal"), (Paper::Tabloid, "Tabloid")].map(|(p, n)| (p, n.to_string()));
                    if let Some(p) = pick(ui, "give paper", t("arch.paper", "Paper"), &g.paper.clone(), &all) {
                        g.paper = p;
                    }
                });
            });
        }
        if g.format == Format::Mermaid {
            self.told_choice(ui, g, false);
            let about = t("arch.mermaid_about", "Mermaid lays it out itself. Colours, tags and what's drawn aren't in it.");
            ui.label(RichText::new(about).size(12.0).weak());
        } else if g.format.is_picture() {
        } else if g.format == Format::Drawing {
            let mut marks = !g.redact;
            ui.checkbox(&mut marks, t("arch.keep_marks", "Have this project know its objects again"));
            g.redact = !marks;
            let about = t("arch.drawing_about", "What's meant is lost: elsewhere these are only shapes, arrows and texts.");
            ui.label(RichText::new(about).size(12.0).weak());
        } else {
            if matches!(g.format, Format::Pdf | Format::Markdown | Format::Html | Format::Llms) {
                ui.horizontal(|ui| {
                    ui.checkbox(&mut g.findings, t("arch.with_findings", "With findings"));
                    if self.memories().is_some_and(|l| !l.is_empty()) {
                        ui.add_space(12.0);
                        ui.checkbox(&mut g.memories, t("arch.with_memories", "With what's remembered"));
                    }
                });
            }
            if g.format == Format::ByHand {
                ui.checkbox(&mut g.ids, t("arch.with_ids", "With ids, so that names can be changed in it"));
            }
            ui.checkbox(&mut g.redact, t("arch.redact", "Leave out what could be private"));
            let whole = "Local paths, mail addresses and links with keys. Comments, proposals and versions aren't in it. It can be changed in any editor, and imported again: what's known is updated.";
            let about = if g.format == Format::ByHand { t("arch.by_hand_about", whole) } else { t("arch.redact_about", "Local paths, mail addresses and links with keys. Decisions are only in what's to read, and only those that were made. What's drawn is only in pictures.") };
            ui.label(RichText::new(about).size(12.0).weak());
        }
        if let Some(p) = &g.problem {
            ui.colored_label(bad(ui), visual(p));
        }
        ui.add_space(6.0);
        let mut keep = true;
        ui.horizontal(|ui| {
            let ready = g.format.fits(&g.scope);
            if ui.add_enabled_ui(ready, |ui| first_button(ui, t("arch.save_as_file", "Save…"), vec2(90.0, 28.0)).clicked()).inner {
                // it's known that there's something to save before it's asked where
                match self.can_give(g) {
                    Ok(()) => self.ask = Some(Ask::Give),
                    Err(e) => g.problem = Some(e),
                }
            }
            if g.format.is_text() && ui.add_enabled(ready, egui::Button::new(t("arch.copy", "Copy"))).clicked() {
                match self.given(g) {
                    Ok(b) => {
                        ui.ctx().copy_text(String::from_utf8_lossy(&b).trim_start_matches('\u{feff}').into());
                        self.tell(t("arch.on_clipboard", "It's on the clipboard"));
                    }
                    Err(e) => g.problem = Some(e),
                }
            }
            keep &= !ui.button(t("buttons.cancel", "Cancel")).clicked();
        });
        keep
    }
}
