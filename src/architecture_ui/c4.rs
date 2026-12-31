//! What the C4 model asks for on a diagram and beside it: the words for the kinds, the key, filling a diagram with what belongs on it,
//! and what's known of an object besides its name: what kind of an app it is, where its code is, and how many there are.

use super::inspector::{head, pick};
use super::{App, ArchitectureDialog, fields};
use crate::app::Dialog;
use crate::architecture::view::key_place;
use crate::architecture::{Command, Diagram, Kind, Level, Link, Model, Object, ObjectKind, Subtype, Words, belongs_on, filled, suggested};
use crate::lang::{fill, t, visual};
use crate::model::new_id;
use crate::ui::{bad, first_button, icon_button, island};
use egui::{Align2, Context, Key, RichText, Ui, vec2};
use serde_json::json;
use std::cell::Cell;

/// Boxes with words next to them.
pub(super) const KEY: &str = "M3 3.5 L8 3.5 L8 7.5 L3 7.5 Z M3 12.5 L8 12.5 L8 16.5 L3 16.5 Z M11 5.5 L17 5.5 M11 14.5 L17 14.5";

thread_local! {
    /// Those of the landscape in front, so that they don't have to be passed to everything that names a kind.
    static WORDS: Cell<Words> = const { Cell::new(Words::App) };
}

/// Has all that names kinds use the words of the landscape in front.
pub(crate) fn speak(w: Words) {
    WORDS.with(|x| x.set(w));
}

pub(super) fn words() -> Words {
    WORDS.with(Cell::get)
}

pub(crate) fn subtype_word(s: Subtype) -> &'static str {
    match s {
        Subtype::WebApp => t("arch.web_app", "Web app"),
        Subtype::MobileApp => t("arch.mobile_app", "Mobile app"),
        Subtype::DesktopApp => t("arch.desktop_app", "Desktop app"),
        Subtype::Service => t("arch.service", "Service"),
        Subtype::Api => t("arch.api", "API"),
        Subtype::Function => t("arch.function", "Function"),
        Subtype::Job => t("arch.job", "Job"),
        Subtype::CommandLine => t("arch.command_line", "Command line"),
        Subtype::Database => t("arch.database", "Database"),
        Subtype::Cache => t("arch.cache", "Cache"),
        Subtype::Queue => t("arch.queue", "Queue"),
        Subtype::Topic => t("arch.topic", "Topic"),
        Subtype::FileStorage => t("arch.file_storage", "File storage"),
        Subtype::Search => t("arch.search_index", "Search"),
        Subtype::Class => t("arch.class", "Class"),
        Subtype::Interface => t("arch.interface", "Interface"),
        Subtype::Struct => t("arch.struct", "Struct"),
        Subtype::Enum => t("arch.enum", "Enum"),
        Subtype::Table => t("arch.table", "Table"),
        Subtype::Type => t("arch.type_in_code", "Type"),
        Subtype::Cloud => t("arch.cloud", "Cloud"),
        Subtype::Region => t("arch.region", "Region"),
        Subtype::Cluster => t("arch.cluster", "Cluster"),
        Subtype::Server => t("arch.server", "Server"),
        Subtype::ContainerRuntime => t("arch.container_runtime", "Container runtime"),
        Subtype::LoadBalancer => t("arch.load_balancer", "Load balancer"),
        Subtype::Firewall => t("arch.firewall", "Firewall"),
        Subtype::Dns => t("arch.dns", "DNS"),
        Subtype::Other => t("arch.other", "Other"),
    }
}

/// What the list of these is called, by what it's about.
fn subtype_title(k: ObjectKind) -> &'static str {
    match k {
        ObjectKind::App if words() == Words::App => t("arch.kind_of_app", "Kind of app"),
        ObjectKind::Store if words() == Words::App => t("arch.kind_of_store", "Kind of store"),
        ObjectKind::App | ObjectKind::Store => t("arch.kind_of_container", "Kind of container"),
        ObjectKind::Code => t("arch.kind_of_code", "Kind of code"),
        _ => t("arch.kind_of_node", "Kind of node"),
    }
}

/// The kinds of objects that most new ones on a level are.
pub(super) fn usual_kind(level: Level) -> ObjectKind {
    match level {
        Level::Landscape | Level::Context => ObjectKind::System,
        l => super::kinds_for(l)[0],
    }
}

/// The kinds that somebody could look for: those that there always are, and the others once there's one.
pub(super) fn kinds_in(m: &Model) -> Vec<ObjectKind> {
    use ObjectKind::*;
    let usual = [Actor, System, App, Store, Component, Group];
    let more = [Code, Node, Infrastructure, Instance].into_iter().filter(|k| m.objects.values().any(|o| o.kind == *k));
    usual.into_iter().chain(more).collect()
}

impl App {
    /// What kind of an app, a store, code or a node something is. What it looks like is offered, and never set by itself.
    pub(super) fn subtype_part(&mut self, ui: &mut Ui, o: &Object) {
        let all = o.kind.subtypes();
        if all.is_empty() {
            return;
        }
        let title = subtype_title(o.kind);
        head(ui, title);
        let mut list: Vec<(Option<Subtype>, String)> = vec![(None, t("arch.not_said", "Not said").into())];
        list.extend(all.iter().map(|s| (Some(*s), subtype_word(*s).to_string())));
        let mut wanted = pick(ui, "subtype", title, &o.subtype, &list);
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        if let Some(s) = suggested(&m, o) {
            let label = fill("arch.looks_like", "Looks like: {kind}. Set it", &[("kind", subtype_word(s))]);
            if ui.add(egui::Button::new(RichText::new(label).size(12.5)).min_size(vec2(ui.available_width(), 24.0))).clicked() {
                wanted = Some(Some(s));
            }
        }
        if let Some(s) = wanted {
            self.patch(&format!("Change type of {}", o.name), Kind::Object, &o.id, json!({ "subtype": s }));
        }
    }

    /// How many of a node or an instance there are. It's kept once the field is left, as one step for all of a drag and for all that's typed.
    pub(super) fn count_part(&mut self, ui: &mut Ui, o: &Object) {
        let label = t("arch.count", "How many");
        let mine = self.architecture.counting.as_ref().filter(|c| c.0 == o.id).map(|c| c.1);
        let mut n = mine.unwrap_or(o.count.unwrap_or(1));
        let now = ui.ctx().cumulative_frame_nr();
        ui.add_space(3.0);
        ui.horizontal(|ui| {
            let l = ui.label(RichText::new(label).size(12.0));
            // the same as a file can have, so that looking at it changes nothing
            let r = ui.add(egui::DragValue::new(&mut n).range(1..=u32::MAX).clamp_existing_to_range(false).speed(0.1)).labelled_by(l.id);
            r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::SpinButton, true, label));
            if r.changed() || mine.is_some() && (r.dragged() || r.has_focus()) {
                self.architecture.counting = Some((o.id.clone(), n, now));
            } else if mine.is_some() {
                if ui.input(|i| i.key_pressed(Key::Escape)) {
                    self.architecture.counting = None;
                }
                self.finish_counting();
            }
        });
    }

    /// Keeps a count that was typed, also if what it's of isn't at the side any more.
    pub(crate) fn finish_counting(&mut self) {
        let Some((id, n, _)) = self.architecture.counting.take() else { return };
        let Some(o) = self.session().and_then(|s| s.model().objects.get(&id).cloned()) else { return };
        if n != o.count.unwrap_or(1) {
            let count = Some(n).filter(|n| *n > 1);
            self.patch(&format!("Change count of {}", o.name), Kind::Object, &id, json!({ "count": count }));
        }
    }

    /// The same once the field isn't shown any more, as something else was selected or another page is open.
    pub(crate) fn look_after_counting(&mut self, ctx: &egui::Context) {
        let Some((id, _, seen)) = &self.architecture.counting else { return };
        let another = self.page().is_none() && self.selected_object().is_none_or(|o| o.id != *id);
        if another || seen + 1 < ctx.cumulative_frame_nr() {
            self.finish_counting();
        } else if *seen < ctx.cumulative_frame_nr() {
            ctx.request_repaint_after(std::time::Duration::from_millis(50));
        }
    }

    /// A button that asks where the code of something is.
    pub(super) fn source_button(&mut self, ui: &mut Ui, o: &Object) {
        let b = egui::Button::new(RichText::new(t("arch.add_source", "Link to its source…")).size(13.0)).min_size(vec2(ui.available_width(), 24.0));
        if ui.add(b).clicked() {
            self.settle();
            self.dialog = Some(Dialog::Architecture(ArchitectureDialog::Source { of: o.id.clone(), path: String::new(), line: String::new(), fresh: true }));
        }
    }

    /// Returns whether it stays open.
    pub(super) fn source_dialog(&mut self, ui: &mut Ui, of: &str, path: &mut String, line: &mut String, fresh: &mut bool) -> bool {
        ui.set_width(420.0);
        ui.heading(t("arch.source_title", "Where its source is"));
        let a = super::dialogs::field(ui, t("arch.source_path", "File, from the root of the repository, or a web address"), path, Some(fresh));
        let b = super::dialogs::field(ui, t("arch.source_line", "Line"), line, None);
        let link = source_link(path, line);
        match &link {
            _ if path.trim().is_empty() => ui.label(RichText::new(t("arch.source_about", "Such as src/orders/total.rs and 42")).weak()),
            Some(l) => ui.label(RichText::new(visual(&l.url)).weak()),
            None => ui.colored_label(bad(ui), t("arch.source_wrong", "That's no file or web address, or no line")),
        };
        let enter = [a, b].iter().any(|e| e.lost_focus()) && ui.input(|i| i.key_pressed(Key::Enter));
        let mut keep = true;
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            let ok = ui.add_enabled_ui(link.is_some(), |ui| first_button(ui, t("arch.save_link", "Save link"), vec2(100.0, 28.0)).clicked()).inner;
            if let Some(l) = link.filter(|_| ok || enter) {
                keep = false;
                let mut links = self.session().and_then(|s| Some(s.model().objects.get(of)?.links.clone())).unwrap_or_default();
                links.insert(0, l);
                self.patch("Add link", Kind::Object, of, json!({ "links": links }));
            }
            keep &= !ui.button(t("buttons.cancel", "Cancel")).clicked();
        });
        keep
    }

    // ------------------------------------------------------------- the key

    /// Puts the key on the diagram, below all else, or takes it off.
    pub fn toggle_key(&mut self) {
        self.settle();
        let Some(d) = self.diagram() else { return };
        let on = d.key.is_none();
        let key = on.then(|| key_place(&d));
        if self.carry_out(if on { "Add a key" } else { "Take the key off" }, vec![Command::Patch { kind: Kind::Diagram, id: d.id.clone(), fields: fields(json!({ "key": key })) }]) && on {
            self.point_out(crate::architecture::view::KEY_ID);
        }
    }

    pub(super) fn key_button(&mut self, ui: &mut Ui) {
        let Some(on) = self.diagram().map(|d| d.key.is_some()) else { return };
        let label = if on { t("arch.key_off", "Take the key off the diagram") } else { t("arch.key_on", "Put a key on the diagram") };
        if icon_button(ui, KEY, label, on, !self.view, 28.0, "").clicked() {
            self.toggle_key();
        }
    }

    // ------------------------------------------------------------- filling

    /// Puts all on the diagram in front that belongs there, with the connections.
    pub fn fill_diagram(&mut self) {
        self.settle();
        let (Some(s), Some(d)) = (self.session(), self.diagram()) else { return };
        let commands = filled(s.model(), &d, &mut new_id);
        if commands.is_empty() {
            return self.tell(t("arch.nothing_to_fill", "Everything that belongs here is on it already"));
        }
        if self.carry_out(&format!("Fill {}", d.name), commands) {
            self.canvas.reset();
        }
    }

    /// What could be on the diagram in front and isn't.
    fn left_off(&self) -> usize {
        self.session().zip(self.diagram()).map_or(0, |(s, d)| belongs_on(s.model(), &d).len())
    }

    pub(super) fn fill_entry(&mut self, ui: &mut Ui) {
        let n = self.left_off();
        if crate::ui::item(ui, t("arch.arrange_all", "Arrange all of it"), "") {
            self.arrange_diagram();
        }
        if n > 0 && crate::ui::item(ui, &fill("arch.fill_n", "Put all that belongs here on it ({count})", &[("count", &n.to_string())]), "") {
            self.fill_diagram();
        }
    }

    /// Whether there's an offer to fill the diagram in front, as it has nothing on it yet.
    pub(crate) fn offers_to_fill(&self) -> bool {
        let empty = |d: &Diagram| d.placements.is_empty() && d.drawing.is_empty() && d.under.is_empty();
        let large = |d: &Diagram| matches!(d.level, Level::Landscape | Level::Deployment);
        self.diagram().is_some_and(|d| large(&d) && empty(&d)) && !self.view && self.architecture.chooser.is_none() && !self.canvas.busy()
    }

    /// Offers to fill a diagram that has nothing on it yet.
    pub(super) fn offer_to_fill(&mut self, ctx: &Context, left: f32, right: f32) {
        let Some(d) = self.diagram().filter(|_| self.offers_to_fill()) else { return };
        let n = self.left_off();
        let about = match d.level {
            Level::Landscape => t("arch.landscape_about", "A diagram of the whole landscape: the people and systems of all domains, and what's between them."),
            _ => t("arch.deployment_about", "A diagram of what runs where. Nodes go around what's on them, and a node can be in another one."),
        };
        let middle = egui::Area::new(egui::Id::unique("fill diagram")).anchor(Align2::CENTER_CENTER, vec2((left - right) / 2.0, 0.0));
        middle.show(ctx, |ui| {
            island(ui).inner_margin(20).show(ui, |ui| {
                ui.set_width(340.0);
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new(t("arch.empty_diagram", "There's nothing on this diagram yet")).size(17.0));
                    crate::ui::wrapped(ui, about, |t| t.weak());
                    ui.add_space(8.0);
                    let label = match d.level {
                        Level::Landscape => t("arch.fill_landscape", "Put all systems and people here"),
                        _ => t("arch.fill_deployment", "Put all that runs there here"),
                    };
                    if n > 0 {
                        if first_button(ui, label, vec2(280.0, 32.0)).clicked() {
                            self.fill_diagram();
                        }
                    } else if d.level == Level::Deployment {
                        if first_button(ui, t("arch.first_node", "Add the first node"), vec2(200.0, 32.0)).clicked() {
                            self.ask_object(Some(ObjectKind::Node), None);
                        }
                    } else {
                        ui.label(RichText::new(t("arch.nothing_in_model", "There's nothing in the model yet.")).weak());
                    }
                });
            });
        });
    }

    /// Whether the words of C4 are used, for the menu of the landscape.
    pub(super) fn words_entry(&mut self, ui: &mut Ui) {
        let Some(l) = self.session().map(|s| s.model().landscape.clone()) else { return };
        let mut on = l.words == Words::C4;
        let about = t("arch.c4_words_about", "Person, software system and container in place of actor, system and app. It's for everybody who opens this landscape.");
        if ui.checkbox(&mut on, t("arch.c4_words", "Use the words of C4")).on_hover_text(about).changed() {
            let words = if on { json!("c4") } else { serde_json::Value::Null };
            self.patch("Change the words for kinds", Kind::Landscape, &l.id, json!({ "words": words }));
            speak(if on { Words::C4 } else { Words::App });
            ui.close();
        }
    }

    /// Asks for a diagram of the whole landscape.
    pub fn ask_landscape_diagram(&mut self) {
        self.settle();
        let Some(l) = self.session().map(|s| s.model().landscape.clone()) else { return };
        self.ask_diagram_of(&l.id, l.name.clone(), Level::Landscape, vec![Level::Landscape]);
    }

    /// Whether going into something leads anywhere. A component only does once there's something in it.
    pub(crate) fn goes_in(&self, object: &str) -> bool {
        let Some(s) = self.session() else { return false };
        let Some(o) = s.model().objects.get(object) else { return false };
        let of = s.model().meant(o);
        of.kind.level_inside().is_some() && (of.kind != ObjectKind::Component || !s.graph().children(&of.id).is_empty() || !s.graph().diagrams(&of.id).is_empty())
    }
}

/// The link to a place in code. A path is from the root of what the project's file is in, and a web address gets the line at its end.
fn source_link(path: &str, line: &str) -> Option<Link> {
    let (path, line) = (path.trim(), line.trim());
    let line: Option<u32> = if line.is_empty() { None } else { Some(line.parse().ok().filter(|l| *l > 0)?) };
    if path.is_empty() {
        return None;
    }
    let web = path.contains("://");
    let full = web || path.starts_with(['/', '~', '.', '\\']) || path.contains(':');
    let base = if full { path.to_string() } else { format!("./{path}") };
    let url = match line.filter(|_| web && !path.contains('#')) {
        Some(l) => format!("{base}#L{l}"),
        None => base,
    };
    let place = path.rsplit_once("://").map_or(path, |p| p.1.rsplit('/').next().unwrap_or(p.1));
    let name = line.map_or(place.to_string(), |l| format!("{place}:{l}"));
    let fine = crate::architecture::links::target(&url) != crate::architecture::links::Target::Refused;
    fine.then(|| Link { id: new_id(), name, url, extra: Default::default() })
}

/// The id of the only one there is, if that's so.
pub(super) fn only<T: Clone>(all: &[T]) -> Option<T> {
    if let [one] = all { Some(one.clone()) } else { None }
}

#[cfg(test)]
mod tests {
    use super::source_link;

    #[test]
    fn a_source_is_a_file_or_a_page_with_its_line() {
        let l = |p: &str, n: &str| source_link(p, n).map(|l| (l.name, l.url));
        let is = |a: &str, b: &str| Some((a.to_string(), b.to_string()));
        assert_eq!(l("src/orders/total.rs", "42"), is("src/orders/total.rs:42", "./src/orders/total.rs"));
        assert_eq!(l(" src/lib.rs ", ""), is("src/lib.rs", "./src/lib.rs"));
        assert_eq!(l("https://git.example.com/shop/blob/main/a.rs", "7"), is("a.rs:7", "https://git.example.com/shop/blob/main/a.rs#L7"));
        assert_eq!(l("src/lib.rs", "x"), None);
        assert_eq!(l("src/lib.rs", "0"), None);
        assert_eq!(l("", "3"), None);
        assert_eq!(l("javascript:alert(1)", ""), None);
    }
}
