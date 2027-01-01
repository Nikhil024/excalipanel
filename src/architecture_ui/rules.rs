//! The page where rules are made, with what each finds now, and what breaks them, which is listed beside the findings and marked on
//! diagrams.

use super::findings::{said, severity_color, severity_icon, severity_word};
use super::history::who;
use super::inspector::{Picked, connection_name, head, pick, search_pick};
use super::objects::{count_line, listed, looker, nothing_here, square};
use super::table::{Col, Table, cell, ground};
use super::{Page, fields, kind_icon, kind_word};
use crate::app::App;
use crate::architecture::findings::{Severity, best_of};
use crate::architecture::radar::Ring;
use crate::architecture::rules::{Breach, Check, Counted, Except, LineNeed, MOST_RULES, Need, Outcome, Rule, SETS, State, What, Which, check_model, count, from_set, in_order};
use crate::architecture::{Command, Graph, Id, Kind, Model, ObjectKind, Subtype, merge_patch, plain_name};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::model::{new_id, now_ms};
use crate::ui::{accent, bad, danger_item, first_button, icon_button, item, wrapped};
use egui::{RichText, Sense, Ui, vec2};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

/// A paper with ticks on it.
pub(super) const RULES: &str = "M4 2.5 L16 2.5 L16 17.5 L4 17.5 Z M6.5 6.5 L7.6 7.6 L9.3 5.6 M6.5 11.5 L7.6 12.6 L9.3 10.6 M11 7 L13.8 7 M11 12 L13.8 12";

/// A rule that's being written, and how it was when that began.
struct Editing {
    /// Nothing for one that isn't there yet.
    id: Option<Id>,
    rule: Rule,
    was: Rule,
    fresh: bool,
}

#[derive(Default)]
pub struct RulesPage {
    table: Table,
    search: String,
    editing: Option<Editing>,
    /// What the rule that's being written would find, for this text of it.
    preview: Option<Preview>,
    made: Option<Made>,
    /// Of the list beside the findings.
    pub breaches: Table,
    pub breach_search: String,
    pub with_left: bool,
    reason: String,
    /// Whether what breaks a rule is marked on diagrams.
    pub marks: bool,
    /// Those that were marked in the last frame, for tests.
    pub marked: Vec<Id>,
}

/// For which state of the model and text of the rule, what it'd find, and how many things it's about.
type Preview = (Arc<Graph>, String, Arc<Outcome>, Vec<usize>);

/// What came of all rules, for which state of the model, decisions of the organization and look at the code.
type Made = (Arc<Graph>, String, usize, Arc<Outcome>);

fn kind_text(w: &What) -> &'static str {
    match w {
        What::Names { .. } => t("arch.rk_names", "Names look like this"),
        What::Uses { .. } => t("arch.rk_uses", "What may use what"),
        What::Shared { .. } => t("arch.rk_shared", "Used by only so many systems"),
        What::Has { .. } => t("arch.rk_has", "Something is said of each"),
        What::LinesHave { .. } => t("arch.rk_lines", "Something is said of each connection"),
        What::Tagged { .. } => t("arch.rk_tagged", "Each has one of these tags"),
        What::MadeWith { .. } => t("arch.rk_made", "What things are made with"),
        What::NoRings { .. } => t("arch.rk_rings", "No rings of dependencies"),
        What::Levels { .. } => t("arch.rk_levels", "Only so many levels"),
        What::AtMost { .. } => t("arch.rk_most", "Only so many of something"),
        What::Text { .. } => t("arch.rk_text", "Words in files"),
        What::FileNames { .. } => t("arch.rk_files", "Names of files"),
        What::Imports { .. } => t("arch.rk_imports", "What files import"),
    }
}

/// One of each kind, as it begins.
fn kinds() -> Vec<What> {
    let w = Which::default;
    let s = String::new;
    vec![
        What::Names { of: w(), like: "^[A-Z]".into(), not: false }, What::Uses { from: w(), to: w(), only: false, relations: vec![] }, What::Shared { of: Which { kinds: vec![ObjectKind::Store], ..w() }, most: 1 },
        What::Has { of: w(), needs: vec![Need::Owner] }, What::LinesHave { from: w(), to: w(), needs: vec![LineNeed::Name] }, What::Tagged { of: w(), tags: vec![], group: None },
        What::MadeWith { of: w(), rings: vec![Ring::Hold], technologies: vec![], only: false }, What::NoRings { of: Which { kinds: vec![ObjectKind::System], ..w() } }, What::Levels { of: Which { kinds: vec![ObjectKind::System], ..w() }, most: 3 },
        What::AtMost { of: Which { kinds: vec![ObjectKind::System], ..w() }, what: Counted::Parts, most: 15 }, What::Text { files: s(), never: s(), always: s() }, What::FileNames { files: s(), like: s(), not: false },
        What::Imports { files: s(), paths: s(), modules: vec![], only: false },
    ]
}

pub(super) fn need_word(n: Need) -> &'static str {
    match n {
        Need::Owner => t("arch.need_owner", "Owner"),
        Need::Description => t("arch.description", "Description"),
        Need::Caption => t("arch.caption", "Caption"),
        Need::Technology => t("arch.technology", "Technology"),
        Need::Tag => t("arch.tag", "Tag"),
        Need::Link => t("arch.need_link", "Link"),
        Need::Place => t("arch.need_place", "Place in the code"),
        Need::Diagram => t("arch.need_diagram", "On a diagram"),
    }
}

/// A row of things that can each be on or off. Says whether any was clicked.
fn chips<T: PartialEq + Copy>(ui: &mut Ui, all: &[(T, String)], on: &mut Vec<T>) -> bool {
    let mut changed = false;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
        for (v, name) in all {
            let is = on.contains(v);
            let mut b = egui::Button::new(RichText::new(name).size(12.0)).corner_radius(9);
            if is {
                b = b.fill(ui.visuals().widgets.active.bg_fill).stroke(egui::Stroke::new(1.0, accent(ui.visuals().dark_mode)));
            }
            let b = ui.add(b);
            b.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, is, name));
            if b.clicked() {
                if is { on.retain(|x| x != v) } else { on.push(*v) }
                changed = true;
            }
        }
    });
    changed
}

/// Things that were chosen from a long list, each with a way to take it out again, and one to add more.
fn chosen(ui: &mut Ui, salt: &str, label: &str, on: &mut Vec<Id>, all: &[(Id, String)]) {
    let some = !on.is_empty();
    let mut taken = |ui: &mut Ui| {
        ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
        let mut gone = None;
        for (i, id) in on.iter().enumerate() {
            let name = all.iter().find(|a| a.0 == *id).map_or_else(|| t("arch.rule_gone", "something that's gone").to_string(), |a| a.1.clone());
            let b = ui.add(egui::Button::new(RichText::new(format!("{}  ×", visual(&name))).size(12.0)).corner_radius(9));
            b.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, fill("arch.take_out", "Take out {name}", &[("name", &name)])));
            if b.clicked() {
                gone = Some(i);
            }
        }
        if let Some(i) = gone {
            on.remove(i);
        }
    };
    if some {
        ui.horizontal_wrapped(|ui| taken(ui));
    }
    let left: Vec<(Id, String)> = all.iter().filter(|a| !on.contains(&a.0)).cloned().collect();
    if !left.is_empty()
        && let Some(Picked::One(id)) = search_pick(ui, salt, label, None, label, left, false)
    {
        on.push(id);
    }
}

fn text_field(ui: &mut Ui, label: &str, text: &mut String, hint: &str) {
    ui.label(RichText::new(label).size(12.0));
    let e = ui.add(egui::TextEdit::singleline(text).desired_width(f32::INFINITY).hint_text(hint).char_limit(1000));
    e.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, label));
}

fn number_field(ui: &mut Ui, label: &str, n: &mut u32) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(12.5));
        let v = ui.add(egui::DragValue::new(n).range(0..=10_000).clamp_existing_to_range(false).speed(0.1));
        v.widget_info(|| egui::WidgetInfo::labeled(egui::Role::SpinButton, true, label));
    });
}

impl App {
    // --------------------------------------------------------------------- what came of them

    /// All rules with what breaks them, worked out once for each change. Those about code have what the last look at that found.
    pub fn rules_here(&mut self) -> Arc<Outcome> {
        let shared = self.shared_verdicts();
        let print = shared.iter().map(|(k, v)| format!("{k}{:?}", v.ring)).collect::<std::collections::BTreeSet<_>>().into_iter().collect::<String>();
        let n = self.architecture.code.looks;
        let Some(g) = self.session().map(|s| s.graph().clone()) else { return Default::default() };
        if let Some((of, p, c, o)) = &self.architecture.rules.made
            && Arc::ptr_eq(of, &g) && *p == print && *c == n
        {
            return o.clone();
        }
        let Some(s) = self.session() else { return Default::default() };
        let mut o = check_model(s.model(), &g, &shared);
        if let Some(c) = self.code_outcome() {
            o = o.and(c);
        }
        let o = Arc::new(o);
        self.architecture.rules.made = Some((g, print, n, o.clone()));
        o
    }

    /// What breaks rules, in the domain that's chosen.
    pub fn breaches_here(&mut self) -> Vec<Breach> {
        let (o, domain) = (self.rules_here(), self.chosen_domain());
        let Some(m) = self.session().map(|s| s.model()) else { return vec![] };
        let here = |b: &&Breach| domain.as_ref().is_none_or(|d| b.objects.is_empty() || b.objects.iter().any(|x| m.objects.get(x).is_some_and(|x| x.domain == *d)));
        o.breaches.iter().filter(here).cloned().collect()
    }

    /// The part of the page of findings that has what breaks rules.
    pub(super) fn breaches_part(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            looker(ui, &mut self.architecture.rules.breach_search, t("arch.search_breaches", "Search these..."));
            self.domain_pick(ui, "domain of the page");
            if ui.button(t("arch.to_rules", "Rules…")).clicked() {
                self.turn_to(Page::Rules);
            }
            let left = self.rules_here().breaches.iter().filter(|b| b.except.is_some()).count();
            if left > 0 || self.architecture.rules.with_left {
                ui.checkbox(&mut self.architecture.rules.with_left, fill("arch.with_left", "Also those left as they are ({n})", &[("n", &left.to_string())]));
            }
        });
        ui.add_space(4.0);
        self.split(ui, Self::breach_table, Self::breach_pane);
    }

    fn breaches_shown(&mut self) -> Vec<Breach> {
        let all = self.breaches_here();
        let p = &self.architecture.rules;
        let text = plain_name(&p.breach_search);
        let Some(m) = self.session().map(|s| s.model()) else { return vec![] };
        let name = |b: &Breach| m.landscape.rules.get(&b.rule).map(|r| r.name.clone()).unwrap_or_default();
        all.into_iter().filter(|b| (p.with_left || b.except.is_none()) && (text.is_empty() || plain_name(&said(&b.text)).contains(&text) || plain_name(&name(b)).contains(&text))).collect()
    }

    fn breach_table(&mut self, ui: &mut Ui) {
        let rows = self.breaches_shown();
        let mut table = std::mem::take(&mut self.architecture.rules.breaches);
        table.chosen.keep(|k| rows.iter().any(|b| b.key == *k));
        count_line(ui, rows.len(), rows.len(), table.chosen.ids.len());
        if rows.is_empty() {
            let none = self.architecture.rules.breach_search.is_empty();
            let has = self.session().is_some_and(|s| !s.model().landscape.rules.is_empty());
            let about = if has {
                (t("arch.rules_kept", "All rules are kept"), t("arch.rules_kept_about", "As far as they can be told: those about code need a look at the code first."))
            } else {
                (t("arch.no_rules", "There are no rules yet"), t("arch.no_rules_about", "Say on the page Rules what's to be so here, or begin with a collection."))
            };
            if nothing_here(ui, none, about) {
                self.architecture.rules.breach_search.clear();
            }
            self.architecture.rules.breaches = table;
            return;
        }
        let ids: Vec<Id> = rows.iter().map(|b| b.key.clone()).collect();
        if self.dialog.is_none() {
            table.keys(ui, &ids);
        }
        let cols = [Col { name: t("arch.severity", "Severity"), width: 96.0, sort: None }, Col { name: t("arch.what_was_found", "What was found"), width: -3.4, sort: None }, Col { name: t("arch.rule", "Rule"), width: -2.2, sort: None }];
        let modifiers = ui.input(|i| i.modifiers);
        let mut picked = std::mem::take(&mut table.chosen);
        let dark = self.prefs.dark;
        let mut show = None;
        table.show(ui, &cols, rows.len(), |ui, i, r, cells| {
            let b = &rows[i];
            let Some(m) = self.session().map(|s| s.model()) else { return };
            let title = said(&b.text);
            let resp = ground(ui, r, &b.key, &format!("{}: {title}", severity_word(b.severity)), picked.has(&b.key));
            let (ink, weak) = (ui.visuals().text_color(), ui.visuals().weak_text_color());
            let gone = b.except.is_some();
            let color = if gone { weak } else { super::knowledge::shade(severity_color(b.severity), dark) };
            icons::paint(ui.painter(), square(cells[0].left() + 9.0, r, 16.0), severity_icon(b.severity), color, 1.5);
            cell(ui.painter(), cells[0].with_min_x(cells[0].left() + 24.0), if gone { t("arch.left", "Left") } else { severity_word(b.severity) }, if gone { weak } else { ink }, 12.5);
            let at = b.file.as_ref().and_then(|(_, f, l)| Some(format!("  {f}:{}", (*l)?))).filter(|_| b.objects.is_empty());
            cell(ui.painter(), cells[1], &visual(&format!("{title}{}", at.unwrap_or_default())), if gone { weak } else { ink }, 13.5);
            cell(ui.painter(), cells[2], &visual(m.landscape.rules.get(&b.rule).map_or("", |r| &r.name)), weak, 12.5);
            if resp.double_clicked() {
                show = Some(b.clone());
            } else if resp.clicked() {
                picked.click(&ids, &b.key, modifiers);
            }
        });
        table.chosen = picked;
        self.architecture.rules.breaches = table;
        if let Some(b) = show {
            self.show_breach(&b);
        }
    }

    fn breach_pane(&mut self, ui: &mut Ui) {
        let ids = self.architecture.rules.breaches.chosen.ids.clone();
        let all = self.breaches_here();
        let picked: Vec<Breach> = ids.iter().filter_map(|k| all.iter().find(|b| b.key == *k)).cloned().collect();
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        match &picked[..] {
            [] => {
                ui.add_space(30.0);
                ui.label(RichText::new(t("arch.breaches_about", "What isn't as the rules of this landscape want it. People made these rules. Choose one to see why the rule is there, or to leave something as it is with a reason.")).weak());
                return;
            }
            [b] => {
                let rule = m.landscape.rules.get(&b.rule).cloned().unwrap_or_default();
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
                    icons::paint(ui.painter(), r, severity_icon(b.severity), super::knowledge::shade(severity_color(b.severity), self.prefs.dark), 1.5);
                    ui.label(RichText::new(severity_word(b.severity)).size(12.0).weak());
                });
                wrapped(ui, &said(&b.text), |t| t.size(15.0));
                if let Some((_, f, l)) = &b.file {
                    let at = format!("{f}{}", l.map(|l| format!(":{l}")).unwrap_or_default());
                    let label = fill("arch.copy_place", "Copy {place}", &[("place", &at)]);
                    if Self::way(ui, super::code::CODE, &visual(&at), true) {
                        ui.ctx().copy_text(at.clone());
                        self.tell(label);
                    }
                }
                head(ui, t("arch.rule", "Rule"));
                if Self::way(ui, RULES, &visual(&rule.name), true) {
                    self.architecture.rules.table.chosen.only(&b.rule);
                    return self.turn_to(Page::Rules);
                }
                if !rule.why.is_empty() {
                    wrapped(ui, &rule.why, |t| t);
                }
                if !b.objects.is_empty() {
                    let g = self.session().map(|s| s.graph().clone());
                    let on = g.and_then(|g| best_of(&m, &g, &b.objects, &b.connections));
                    let show = ui.add_enabled_ui(on.is_some(), |ui| first_button(ui, t("arch.show_finding", "Show it on a diagram"), vec2(ui.available_width(), 28.0))).inner;
                    if show.on_disabled_hover_text(t("arch.on_none", "That isn't on any diagram")).clicked() {
                        return self.show_breach(b);
                    }
                    head(ui, t("arch.its_about", "It's about"));
                }
                for o in b.objects.iter().take(25) {
                    let Some(x) = m.objects.get(o) else { continue };
                    if Self::way(ui, kind_icon(x.kind), &visual(&m.path_of(o)), true) {
                        return self.show_row(Kind::Object, o);
                    }
                }
                for c in b.connections.iter().take(25) {
                    if Self::way(ui, Page::Connections.icon(), &visual(&connection_name(&m, c)), true) {
                        return self.show_row(Kind::Connection, c);
                    }
                }
            }
            several => {
                ui.label(RichText::new(fill("arch.selected", "{count} selected", &[("count", &several.len().to_string())])).strong());
            }
        }
        self.breach_choices(ui, &m, &picked);
        ui.add_space(12.0);
    }

    /// Whether these stay as they are.
    fn breach_choices(&mut self, ui: &mut Ui, m: &Model, all: &[Breach]) {
        if let [Breach { except: Some(e), .. }] = all {
            head(ui, t("arch.left_as_it_is", "Left as it is"));
            wrapped(ui, &e.reason, |t| t);
            ui.label(RichText::new(visual(&if e.time > 0 { format!("{}, {}", who(&e.author), super::overview::ago(e.time)) } else { who(&e.author) })).size(12.0).weak());
        }
        if self.view {
            return;
        }
        // what an exception is about: the file, the connection, or what comes first
        let about = |b: &Breach| b.file.as_ref().map(|f| crate::architecture::code::Glob::only(&f.1)).or_else(|| b.connections.first().filter(|_| b.connections.len() == 1).cloned()).or_else(|| b.objects.first().cloned());
        let mut out: BTreeMap<Id, serde_json::Map<String, Value>> = BTreeMap::new();
        if all.iter().any(|b| b.except.is_some()) {
            if ui.button(t("arch.look_again", "Look at it again")).clicked() {
                for b in all.iter().filter(|b| b.except.is_some()) {
                    let Some(r) = m.landscape.rules.get(&b.rule) else { continue };
                    let own: Vec<String> = b.objects.iter().flat_map(|o| m.above(o).into_iter().map(|a| a.id.clone()).chain([o.clone()])).chain(b.connections.iter().cloned()).collect();
                    let fits = |k: &String| own.contains(k) || b.file.as_ref().is_some_and(|f| *k == f.1 || crate::architecture::code::Glob::new(k).is_ok_and(|g| g.fits(&f.1)));
                    out.entry(b.rule.clone()).or_default().extend(r.except.keys().filter(|k| fits(k)).map(|k| (k.clone(), Value::Null)));
                }
                self.patch_excepts("Look at it again", out);
            }
            return;
        }
        head(ui, t("arch.leave_it", "Leave it as it is"));
        let label = t("arch.leave_why", "Why it's fine this way");
        let reason = &mut self.architecture.rules.reason;
        let e = ui.add(egui::TextEdit::multiline(reason).desired_rows(2).desired_width(f32::INFINITY).hint_text(label).char_limit(1000));
        e.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, label));
        let text = reason.trim().to_string();
        if ui.add_enabled(!text.is_empty(), egui::Button::new(t("arch.leave_button", "Leave it"))).on_disabled_hover_text(t("arch.leave_say_why", "Say why first")).clicked() {
            reason.clear();
            let author = self.session().map(|s| s.author.clone()).unwrap_or_default();
            for b in all {
                if let Some(k) = about(b) {
                    out.entry(b.rule.clone()).or_default().insert(k, json!(Except { reason: text.clone(), author: author.clone(), time: now_ms(), extra: Default::default() }));
                }
            }
            self.patch_excepts("Leave it as it is", out);
        }
        ui.label(RichText::new(t("arch.except_about", "It's kept with the rule, as an exception.")).size(12.0).weak());
    }

    fn patch_excepts(&mut self, label: &str, all: BTreeMap<Id, serde_json::Map<String, Value>>) {
        let rules: serde_json::Map<String, Value> = all.into_iter().map(|(r, e)| (r, json!({ "except": e }))).collect();
        self.patch_landscape(label, json!({ "rules": rules }));
    }

    /// Opens the diagram that shows most of it, with that in the light.
    pub fn show_breach(&mut self, b: &Breach) {
        let Some(d) = self.session().and_then(|s| best_of(s.model(), s.graph(), &b.objects, &b.connections)) else { return self.tell(t("arch.on_none", "That isn't on any diagram")) };
        self.light_up(&d, said(&b.text), severity_color(b.severity), &b.objects, &b.connections);
    }

    // -------------------------------------------------------------------------- on diagrams

    pub(super) fn rules_switch(&mut self, ui: &mut Ui) {
        if self.session().is_none_or(|s| s.model().landscape.rules.is_empty()) || self.page().is_some() {
            return;
        }
        ui.checkbox(&mut self.architecture.rules.marks, t("arch.mark_breaches", "Mark what breaks a rule"));
    }

    /// Small marks at what breaks a rule, over the drawing.
    pub(super) fn show_breaches(&mut self, ui: &Ui) {
        self.architecture.rules.marked.clear();
        if !self.architecture.rules.marks || self.is_playing() {
            return;
        }
        let Some(d) = self.diagram() else { return };
        let o = self.rules_here();
        let mut by: HashMap<&Id, Vec<&Breach>> = HashMap::new();
        for b in o.open() {
            // a connection has it if there's one, and else what it's first about
            if b.connections.is_empty() { b.objects.first().into_iter().for_each(|x| by.entry(x).or_default().push(b)) } else { b.connections.iter().for_each(|x| by.entry(x).or_default().push(b)) }
        }
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        let dark = self.prefs.dark;
        let zoom = (self.canvas.zoom as f32).clamp(0.6, 1.3);
        let mut marked = vec![];
        for (id, of) in d.placements.values().map(|p| (&p.id, m.objects.get(&p.object).map_or(&p.object, |o| &m.meant(o).id))).chain(d.edges.values().map(|e| (&e.id, &e.connection))) {
            let (Some(l), Some(e)) = (by.get(of), self.ed.get(id).filter(|e| !self.ed.is_veiled(e))) else { continue };
            let at = if e.has_points() {
                let path = super::motion::Path::of(e);
                path.part(path.length() * 0.3, path.length() * 0.3 + 1.0).first().map(|p| self.canvas.to_screen(*p))
            } else {
                let b = crate::shape::scene_bounds(e);
                Some(self.canvas.to_screen([b.x2, b.y1]))
            };
            let Some(at) = at else { continue };
            let severity = l.iter().map(|b| b.severity).min().unwrap_or(Severity::Low);
            let color = super::knowledge::shade(severity_color(severity), dark);
            let size = 20.0 * zoom;
            let r = egui::Rect::from_center_size(at, vec2(size, size));
            ui.painter().circle(at, size * 0.62, ui.visuals().panel_fill, egui::Stroke::new(1.5, color));
            icons::paint(ui.painter(), r.shrink(size * 0.14), severity_icon(severity), color, 1.5);
            let names: Vec<String> = l.iter().take(6).map(|b| said(&b.text)).collect();
            let resp = ui.interact(r.expand(2.0), ui.scope_id().with(("breach", id)), Sense::hover());
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, names.join("; ")));
            resp.on_hover_ui(|ui| {
                ui.set_max_width(320.0);
                for n in &names {
                    ui.label(visual(n));
                }
                if l.len() > names.len() {
                    ui.label(fill("arch.n_more", "{n} more", &[("n", &(l.len() - names.len()).to_string())]));
                }
            });
            marked.push(of.clone());
        }
        self.architecture.rules.marked = marked;
    }

    // -------------------------------------------------------------------------- making them

    /// Keeps what was written of a rule, before something else is looked at. What can't be kept stays to be mended.
    pub(super) fn keep_rule(&mut self) {
        let Some(e) = self.architecture.rules.editing.take() else { return };
        if e.rule == e.was || e.id.is_none() {
            // a new one isn't there before somebody adds it, but isn't lost either
            if e.id.is_none() && e.rule != e.was { self.architecture.rules.editing = Some(e) }
            return;
        }
        self.save_rule(e);
    }

    fn save_rule(&mut self, e: Editing) -> bool {
        let mut r = e.rule.clone();
        r.name = r.name.split_whitespace().collect::<Vec<_>>().join(" ");
        r.why = r.why.trim().into();
        if r.name.is_empty() {
            r.name = e.was.name.clone();
        }
        let Some(m) = self.session().map(|s| s.model().clone()) else { return false };
        let (id, v, label) = match &e.id {
            Some(id) => {
                let Some(old) = m.landscape.rules.get(id) else { return false };
                // only what was changed here, as somebody else may have changed the rest
                let mut v = merge_patch(&json!(e.was), &json!(r));
                // but for what's checked, of which a mixture would be nothing that anybody knows
                if r.check != e.was.check {
                    v["check"] = merge_patch(&json!(old.check), &json!(r.check));
                }
                if v.as_object().is_none_or(|v| v.is_empty()) {
                    return true;
                }
                (id.clone(), v, format!("Change the rule {}", old.name))
            }
            None => {
                r.order = m.landscape.rules.values().map(|r| r.order + 1.0).fold(0.0, f64::max);
                (new_id(), json!(r), format!("Add the rule {}", r.name))
            }
        };
        let done = self.patch_landscape(&label, json!({ "rules": { id.clone(): v } }));
        if done {
            self.architecture.rules.table.chosen.only(&id);
        }
        done
    }

    pub(super) fn rules_page(&mut self, ui: &mut Ui) {
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        let busy = self.hears_of_code(ui.ctx());
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
            looker(ui, &mut self.architecture.rules.search, t("arch.search_rules", "Search rules..."));
            if self.view {
                return;
            }
            let room = m.landscape.rules.len() < MOST_RULES;
            if ui.add_enabled(room, egui::Button::new(t("arch.new_rule", "New rule"))).clicked() {
                self.keep_rule();
                let r = Rule { name: String::new(), ..Default::default() };
                self.architecture.rules.table.chosen.clear();
                self.architecture.rules.editing = Some(Editing { id: None, rule: r.clone(), was: Rule { severity: Severity::Low, ..r }, fresh: true });
            }
            let b = ui.add_enabled(room, egui::Button::new(t("arch.from_collection", "From a collection…")));
            egui::Popup::menu(&b).show(|ui| {
                ui.set_width(340.0);
                for s in &SETS {
                    let there = s.rules.iter().filter(|r| m.landscape.rules.values().any(|x| x.from == format!("{}/{}", s.key, r.key))).count();
                    let label = if there == s.rules.len() { format!("{}  ✓", s.name) } else { format!("{} ({})", s.name, s.rules.len() - there) };
                    ui.menu_button(label, |ui| {
                        ui.set_width(380.0);
                        wrapped(ui, s.about, |t| t.size(12.0).weak());
                        if there < s.rules.len() && item(ui, t("arch.add_all_rules", "Add all of these"), "") {
                            self.add_rules(s.key, None, s.name);
                        }
                        ui.separator();
                        for r in s.rules {
                            let is = m.landscape.rules.values().any(|x| x.from == format!("{}/{}", s.key, r.key));
                            let b = ui.add_enabled(!is, egui::Button::new(RichText::new(r.name).size(13.0)).frame(false).wrap()).on_hover_text(r.why);
                            if b.clicked() {
                                self.add_rules(s.key, Some(r.key), r.name);
                                ui.close();
                            }
                        }
                    });
                }
            });
            if !crate::IN_A_PAGE && m.landscape.rules.values().any(Rule::is_of_code) {
                if busy {
                    ui.spinner();
                } else if self.code_folders().is_empty() {
                    if ui.button(t("arch.choose_code", "Choose where the code is…")).clicked() {
                        self.turn_to(Page::Code);
                    }
                } else if ui.button(t("arch.look_at_code", "Look at the code")).clicked() {
                    self.keep_rule();
                    self.look_at_code();
                }
            }
        });
        let o = self.rules_here();
        self.rules_summary(ui, &m, &o);
        ui.add_space(4.0);
        self.split(ui, |app, ui| app.rules_table(ui, &m, &o), |app, ui| app.rule_pane(ui, &m, &o));
    }

    /// How they came out, and what was looked at for that.
    fn rules_summary(&mut self, ui: &mut Ui, m: &Model, o: &Outcome) {
        if m.landscape.rules.is_empty() {
            return;
        }
        let n = |f: &dyn Fn(&State) -> bool| o.states.values().filter(|s| f(s)).count().to_string();
        let v = [
            ("kept", n(&|s| *s == State::Kept)), ("broken", n(&|s| matches!(s, State::Broken(_)))), ("objects", o.objects.to_string()), ("connections", o.connections.to_string()), ("files", o.files.to_string()),
        ];
        let v: Vec<(&str, &str)> = v.iter().map(|(a, b)| (*a, b.as_str())).collect();
        let code = o.files > 0;
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(fill("arch.rules_counts", "Kept: {kept}, broken: {broken}", &v)).strong());
            let text = if code { fill("arch.rules_looked", "Looked at: {objects} objects, {connections} connections and {files} files", &v) } else { fill("arch.rules_looked_model", "Looked at: {objects} objects and {connections} connections", &v) };
            ui.label(RichText::new(text).size(12.5).weak());
            let left: usize = o.left_out.values().map(|l| l.0).sum();
            if left > 0 {
                let l = ui.label(RichText::new(fill("arch.not_read_files", "{n} files weren't read", &[("n", &left.to_string())])).size(12.5).weak());
                l.on_hover_ui(|ui| {
                    for (why, (n, l)) in &o.left_out {
                        ui.label(format!("{n}: {why}, {}", l.join(", ")));
                    }
                });
            }
            if o.cut {
                ui.label(RichText::new(t("arch.rules_cut", "There's more than what's told here.")).size(12.5).weak());
            }
            if o.open().next().is_some() && ui.link(RichText::new(t("arch.what_breaks_them", "What breaks them")).size(12.5)).clicked() {
                self.architecture.findings.rules = true;
                self.turn_to(Page::Findings);
            }
        });
    }

    fn add_rules(&mut self, set: &str, one: Option<&str>, name: &str) {
        self.keep_rule();
        let Some(new) = self.session().map(|s| from_set(set, one, s.model().landscape.rules.values(), &mut new_id)) else { return };
        let first = new.first().map(|r| r.0.clone());
        let all: serde_json::Map<String, Value> = new.into_iter().map(|(id, r)| (id, json!(r))).collect();
        if self.patch_landscape(&format!("Add rules: {name}"), json!({ "rules": all }))
            && let Some(f) = first
        {
            self.architecture.rules.table.chosen.only(&f);
        }
    }

    fn rules_table(&mut self, ui: &mut Ui, m: &Model, o: &Outcome) {
        let text = plain_name(&self.architecture.rules.search);
        let rows: Vec<(&Id, &Rule)> = in_order(m).into_iter().filter(|(_, r)| text.is_empty() || plain_name(&r.name).contains(&text) || plain_name(&r.why).contains(&text)).collect();
        let mut table = std::mem::take(&mut self.architecture.rules.table);
        table.chosen.keep(|k| m.landscape.rules.contains_key(k));
        if rows.is_empty() {
            let none = m.landscape.rules.is_empty();
            let about = (t("arch.no_rules", "There are no rules yet"), t("arch.no_rules_here", "Say what's to be so: what things have to have, what may use what, which words have no place in the code. A collection is a good start, and each rule in it can be changed."));
            if nothing_here(ui, none, about) {
                self.architecture.rules.search.clear();
            }
            self.architecture.rules.table = table;
            return;
        }
        let ids: Vec<Id> = rows.iter().map(|r| r.0.clone()).collect();
        let before = table.chosen.ids.clone();
        if self.dialog.is_none() {
            table.keys(ui, &ids);
        }
        let cols = [Col { name: t("arch.rule", "Rule"), width: -3.0, sort: None }, Col { name: t("arch.severity", "Severity"), width: 84.0, sort: None }, Col { name: t("arch.how_it_is", "How it is"), width: -1.6, sort: None }];
        let modifiers = ui.input(|i| i.modifiers);
        let mut picked = std::mem::take(&mut table.chosen);
        let dark = self.prefs.dark;
        table.show(ui, &cols, rows.len(), |ui, i, r, cells| {
            let (id, x) = rows[i];
            let (word, color) = self.state_text(o.states.get(id), x);
            let resp = ground(ui, r, id, &format!("{}, {word}", x.name), picked.has(id));
            let (ink, weak) = (ui.visuals().text_color(), ui.visuals().weak_text_color());
            let ink = if x.off { weak } else { ink };
            icons::paint(ui.painter(), square(cells[0].left() + 8.0, r, 15.0), if x.is_of_code() { super::code::CODE } else { RULES }, ink, 1.2);
            cell(ui.painter(), cells[0].with_min_x(cells[0].left() + 21.0), &visual(&x.name), ink, 13.5);
            icons::paint(ui.painter(), square(cells[1].left() + 8.0, r, 14.0), severity_icon(x.severity), if x.off { weak } else { super::knowledge::shade(severity_color(x.severity), dark) }, 1.4);
            cell(ui.painter(), cells[1].with_min_x(cells[1].left() + 20.0), severity_word(x.severity), weak, 12.5);
            cell(ui.painter(), cells[2], &word, color.unwrap_or(weak), 12.5);
            if resp.clicked() {
                picked.click(&ids, id, modifiers);
            }
        });
        table.chosen = picked;
        let moved = table.chosen.ids != before;
        self.architecture.rules.table = table;
        if moved {
            let now = self.architecture.rules.table.chosen.ids.clone();
            self.keep_rule();
            // what's kept chooses itself, and that isn't what was clicked
            self.architecture.rules.table.chosen.ids = now;
            if !self.architecture.rules.table.chosen.ids.is_empty() {
                self.architecture.rules.editing = None;
            }
        }
    }

    fn state_text(&self, s: Option<&State>, r: &Rule) -> (String, Option<egui::Color32>) {
        let c = |c: &str| Some(super::knowledge::shade(c, self.prefs.dark));
        match s {
            _ if r.off => (t("arch.rule_off", "Off").into(), None),
            Some(State::Kept) => (t("arch.rule_kept", "Kept").into(), c("#2f9e44")),
            Some(State::Broken(1)) => (t("arch.rule_broken_once", "Broken once").into(), c(severity_color(r.severity))),
            Some(State::Broken(n)) => (fill("arch.rule_broken", "Broken {n} times", &[("n", &n.to_string())]), c(severity_color(r.severity))),
            Some(State::Unclear(t_)) => (fill("arch.rule_unclear", "Can't be told: {why}", &[("why", &said(t_))]), c("#e8590c")),
            _ => (t("arch.rule_no_code", "Look at the code to know").into(), None),
        }
    }

    fn rule_pane(&mut self, ui: &mut Ui, m: &Model, o: &Outcome) {
        let ids = self.architecture.rules.table.chosen.ids.clone();
        let new = self.architecture.rules.editing.as_ref().is_some_and(|e| e.id.is_none());
        if ids.len() > 1 && !new {
            ui.label(RichText::new(fill("arch.selected", "{count} selected", &[("count", &ids.len().to_string())])).strong());
            if self.view {
                return;
            }
            let all = |v: Value| -> Value { json!({ "rules": ids.iter().map(|i| (i.clone(), v.clone())).collect::<serde_json::Map<_, _>>() }) };
            if ui.button(t("arch.turn_off", "Turn off")).clicked() {
                self.patch_landscape("Turn rules off", all(json!({ "off": true })));
            }
            if ui.button(t("arch.turn_on", "Turn on")).clicked() {
                self.patch_landscape("Turn rules on", all(json!({ "off": null })));
            }
            if ui.button(RichText::new(t("arch.delete_rules", "Delete")).color(bad(ui))).clicked() {
                self.patch_landscape("Delete rules", all(Value::Null));
            }
            return;
        }
        let id = ids.first().cloned();
        if !new {
            let Some((id, r)) = id.and_then(|i| Some((i.clone(), m.landscape.rules.get(&i)?.clone()))) else {
                self.architecture.rules.editing = None;
                ui.add_space(24.0);
                ui.label(RichText::new(t("arch.rules_about", "Each rule has a name, a reason and a severity. Choose one to see what it says and what it finds. They're in the project, so everybody has the same ones, and builds can check them with excalipanel-cli.")).weak());
                return;
            };
            let e = &mut self.architecture.rules.editing;
            // somebody else may have changed it, or a step was taken back, while nothing was typed here
            if e.as_ref().is_none_or(|e| e.id.as_ref() != Some(&id) || e.rule == e.was && e.was != r) {
                *e = Some(Editing { id: Some(id), rule: r.clone(), was: r, fresh: false });
            }
        }
        let Some(mut e) = self.architecture.rules.editing.take() else { return };
        let mut act = None;
        ui.add_enabled_ui(!self.view, |ui| act = self.rule_fields(ui, m, &mut e));
        self.rule_preview(ui, m, o, &e);
        if let (Some(id), false) = (&e.id, self.view) {
            self.rule_exceptions(ui, m, id, &e.was);
        }
        match act {
            Some(Act::Save) => {
                if !self.save_rule(Editing { id: e.id.clone(), rule: e.rule.clone(), was: e.was.clone(), fresh: false }) {
                    self.architecture.rules.editing = Some(e);
                }
            }
            Some(Act::Drop) => self.architecture.rules.editing = None,
            Some(Act::Delete) => {
                if let Some(id) = &e.id {
                    self.patch_landscape(&format!("Delete the rule {}", e.was.name), json!({ "rules": { id.clone(): null } }));
                }
            }
            Some(Act::Copy) => {
                let r = Rule { name: crate::architecture::free_name(&e.rule.name, |n| m.landscape.rules.values().any(|r| plain_name(&r.name) == n)), from: String::new(), except: BTreeMap::new(), ..e.rule.clone() };
                self.architecture.rules.table.chosen.clear();
                self.architecture.rules.editing = Some(Editing { id: None, was: Rule::default(), rule: r, fresh: true });
            }
            None => self.architecture.rules.editing = Some(e),
        }
        ui.add_space(14.0);
    }

    fn rule_fields(&mut self, ui: &mut Ui, m: &Model, e: &mut Editing) -> Option<Act> {
        let mut act = None;
        let changed = e.rule != e.was;
        ui.horizontal(|ui| {
            ui.label(RichText::new(if e.id.is_none() { t("arch.new_rule", "New rule") } else { t("arch.rule", "Rule") }).size(15.0));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if e.id.is_some() {
                    let b = icon_button(ui, icons::MORE, t("arch.more", "More"), false, true, 24.0, "");
                    egui::Popup::menu(&b).show(|ui| {
                        ui.set_width(170.0);
                        if item(ui, t("arch.copy_rule", "Make another like it"), "") {
                            act = Some(Act::Copy);
                        }
                        if danger_item(ui, t("arch.delete_rule", "Delete rule")) {
                            act = Some(Act::Delete);
                        }
                    });
                }
            });
        });
        ui.label(RichText::new(t("arch.name", "Name")).size(12.0));
        let f = ui.add(egui::TextEdit::singleline(&mut e.rule.name).desired_width(f32::INFINITY).hint_text(t("arch.rule_name_hint", "What's to be so, as a sentence")).char_limit(200));
        f.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, t("arch.name", "Name")));
        if std::mem::take(&mut e.fresh) {
            f.request_focus();
        }
        ui.label(RichText::new(t("arch.why_the_rule", "Why it's there")).size(12.0));
        let f = ui.add(egui::TextEdit::multiline(&mut e.rule.why).desired_rows(2).desired_width(f32::INFINITY).hint_text(t("arch.why_hint", "Whoever breaks it reads this")).char_limit(1000));
        f.widget_info(|| egui::WidgetInfo::labeled(egui::Role::MultilineTextInput, true, t("arch.why_the_rule", "Why it's there")));
        ui.horizontal(|ui| {
            ui.scope(|ui| {
                ui.set_max_width(120.0);
                let all = Severity::ALL.map(|s| (s, severity_word(s).to_string()));
                if let Some(s) = pick(ui, "rule severity", t("arch.severity", "Severity"), &e.rule.severity, &all) {
                    e.rule.severity = s;
                }
            });
            let mut on = !e.rule.off;
            if ui.checkbox(&mut on, t("arch.rule_is_on", "It's on")).changed() {
                e.rule.off = !on;
            }
        });
        head(ui, t("arch.what_is_checked", "What's checked"));
        let Check::Known(what) = &mut e.rule.check else {
            ui.label(RichText::new(t("arch.rule_from_newer", "A newer version of the app made this. It's kept, and can't be checked or changed here.")).weak());
            return act;
        };
        let all: Vec<(String, String)> = kinds().iter().map(|w| (w.id().to_string(), kind_text(w).to_string())).collect();
        if let Some(k) = pick(ui, "rule kind", t("arch.what_is_checked", "What's checked"), &what.id().to_string(), &all)
            && let Some(w) = kinds().into_iter().find(|w| w.id() == k)
        {
            **what = w;
        }
        self.check_fields(ui, m, what);
        if let Some(t_) = e.rule.trouble(m) {
            ui.label(RichText::new(fill("arch.rule_unclear", "Can't be told: {why}", &[("why", &said(&t_))])).size(12.5).color(super::knowledge::shade("#e8590c", self.prefs.dark)));
        }
        ui.add_space(6.0);
        if changed || e.id.is_none() {
            ui.horizontal(|ui| {
                let ready = !e.rule.name.trim().is_empty();
                let label = if e.id.is_none() { t("arch.add_rule", "Add it") } else { t("arch.save", "Save") };
                if ui.add_enabled_ui(ready, |ui| first_button(ui, label, vec2(100.0, 28.0))).inner.clicked() {
                    act = Some(Act::Save);
                }
                if ui.button(if e.id.is_none() { t("buttons.cancel", "Cancel") } else { t("arch.as_it_was_before", "As it was") }).clicked() {
                    act = Some(Act::Drop);
                }
            });
        }
        act
    }

    fn check_fields(&mut self, ui: &mut Ui, m: &Model, what: &mut What) {
        let of = t("arch.which_ones", "Which ones");
        match what {
            What::Names { of: w, like, not } => {
                self.which_fields(ui, m, "of", of, w);
                text_field(ui, t("arch.regex", "A regular expression"), like, "^[A-Z]");
                ui.checkbox(not, t("arch.regex_not", "Names mustn't look like it"));
            }
            What::Uses { from, to, only, .. } => {
                self.which_fields(ui, m, "from", t("arch.these", "These"), from);
                let mut o = *only;
                let all = [(false, t("arch.must_not_use", "mustn't use").to_string()), (true, t("arch.may_only_use", "may only use").into())];
                if let Some(x) = pick(ui, "uses only", t("arch.may_or_not", "Whether they may"), &o, &all) {
                    o = x;
                }
                *only = o;
                self.which_fields(ui, m, "to", t("arch.those", "Those"), to);
            }
            What::Shared { of: w, most } => {
                self.which_fields(ui, m, "of", of, w);
                number_field(ui, t("arch.most_systems", "Systems that use it, at most"), most);
            }
            What::Has { of: w, needs } => {
                self.which_fields(ui, m, "of", of, w);
                ui.label(RichText::new(t("arch.has_all", "Each has")).size(12.0));
                let all = [Need::Owner, Need::Description, Need::Caption, Need::Technology, Need::Tag, Need::Link, Need::Place, Need::Diagram].map(|n| (n, need_word(n).to_string()));
                chips(ui, &all, needs);
            }
            What::LinesHave { from, to, needs } => {
                self.which_fields(ui, m, "from", t("arch.lines_from", "Connections from"), from);
                self.which_fields(ui, m, "to", t("arch.lines_to", "to"), to);
                ui.label(RichText::new(t("arch.has_all", "Each has")).size(12.0));
                let all = [
                    (LineNeed::Name, t("arch.name", "Name").to_string()), (LineNeed::Relation, t("arch.relation", "Kind of connection").into()), (LineNeed::Technology, t("arch.technology", "Technology").into()), (LineNeed::Description, t("arch.description", "Description").into()),
                ];
                chips(ui, &all, needs);
            }
            What::Tagged { of: w, tags, group } => {
                self.which_fields(ui, m, "of", of, w);
                ui.label(RichText::new(t("arch.one_of_tags", "One of these tags")).size(12.0));
                chosen(ui, "tagged", t("arch.add_a_tag", "Add a tag"), tags, &tag_names(m));
                let all: Vec<(Id, String)> = m.tag_groups.values().map(|g| (g.id.clone(), g.name.clone())).collect();
                match search_pick(ui, "tagged group", t("arch.or_of_group", "Or one of a group"), group.as_ref(), t("arch.no_tag_group", "No group of tags"), all, false) {
                    Some(Picked::One(g)) => *group = Some(g),
                    Some(Picked::Nothing) => *group = None,
                    _ => {}
                }
            }
            What::MadeWith { of: w, rings, technologies, only } => {
                self.which_fields(ui, m, "of", of, w);
                let all = [(false, t("arch.not_made_with", "aren't made with").to_string()), (true, t("arch.only_made_with", "are only made with").into())];
                if let Some(x) = pick(ui, "made only", t("arch.may_or_not", "Whether they may"), only, &all) {
                    *only = x;
                }
                ui.label(RichText::new(t("arch.on_rings", "What's on these rings of the radar")).size(12.0));
                chips(ui, &Ring::ALL.map(|r| (r, super::radar::ring_word(r).to_string())), rings);
                ui.label(RichText::new(t("arch.and_these", "And these")).size(12.0));
                let all: Vec<(Id, String)> = m.technologies.values().map(|t| (t.id.clone(), t.name.clone())).collect();
                chosen(ui, "made with", t("arch.add_technology", "Add a technology"), technologies, &all);
            }
            What::NoRings { of: w } => self.which_fields(ui, m, "of", of, w),
            What::Levels { of: w, most } => {
                self.which_fields(ui, m, "of", of, w);
                number_field(ui, t("arch.most_levels", "Levels at most, with itself"), most);
            }
            What::AtMost { of: w, what, most } => {
                self.which_fields(ui, m, "of", of, w);
                let all = [(Counted::Parts, t("arch.count_parts", "Things in it").to_string()), (Counted::Uses, t("arch.count_uses", "Others that it uses").into()), (Counted::UsedBy, t("arch.count_used", "Others that use it").into())];
                if let Some(x) = pick(ui, "counted", t("arch.what_is_counted", "What's counted"), what, &all) {
                    *what = x;
                }
                number_field(ui, t("arch.at_most", "At most"), most);
            }
            What::Text { files, never, always } => {
                text_field(ui, t("arch.in_files", "In these files"), files, "src/**/*.{ts,js}");
                text_field(ui, t("arch.never_in", "What no line has, as a regular expression"), never, "console\\.log");
                text_field(ui, t("arch.always_in", "What each file has"), always, "Copyright");
            }
            What::FileNames { files, like, not } => {
                text_field(ui, t("arch.of_files", "Names of these files"), files, "src/**/*.ts");
                text_field(ui, t("arch.regex", "A regular expression"), like, "^[a-z-]+\\.ts$");
                ui.checkbox(not, t("arch.regex_not", "Names mustn't look like it"));
            }
            What::Imports { files, paths, modules, only } => {
                text_field(ui, t("arch.these_files", "These files"), files, "src/ui/**");
                let all = [(false, t("arch.must_not_import", "mustn't import").to_string()), (true, t("arch.may_only_import", "may only import").into())];
                if let Some(x) = pick(ui, "imports only", t("arch.may_or_not", "Whether they may"), only, &all) {
                    *only = x;
                }
                text_field(ui, t("arch.those_files", "Files and folders of the repository"), paths, "src/db/**");
                let before = modules.join(", ");
                let mut l = before.clone();
                text_field(ui, t("arch.modules", "Modules by their names, with commas between"), &mut l, "lodash, java.util.*");
                if l != before {
                    *modules = l.split(',').map(|m| m.trim_start().to_string()).collect();
                    if modules.iter().all(|m| m.is_empty()) {
                        modules.clear();
                    }
                }
                ui.label(RichText::new(t("arch.imports_about", "Import lines of the usual languages are read one by one. What's put together while a program runs isn't seen.")).size(12.0).weak());
            }
        }
    }

    /// Some objects: what kinds, where, with which tags and the like. Only what's said is shown at first.
    fn which_fields(&mut self, ui: &mut Ui, m: &Model, salt: &str, label: &str, w: &mut Which) {
        use ObjectKind::*;
        ui.label(RichText::new(format!("{label}: {}", which_text(m, w))).size(12.5));
        let all = [Actor, System, App, Store, Component, Code].map(|k| (k, kind_word(k).to_string()));
        let kinds = chips(ui, &all, &mut w.kinds);
        if kinds {
            // what none of the kinds can be goes along
            let of: Vec<Subtype> = w.kinds.iter().flat_map(|k| k.subtypes()).copied().collect();
            w.subtypes.retain(|s| of.contains(s));
        }
        egui::CollapsingHeader::new(RichText::new(t("arch.only_some", "Only some of them")).size(12.0)).id_salt(("which", salt)).default_open(false).show(ui, |ui| {
            // without any kind it's about these too
            let subtypes: Vec<(Subtype, String)> = [App, Store].iter().filter(|k| w.kinds.is_empty() && !w.subtypes.is_empty() || w.kinds.contains(k)).flat_map(|k| k.subtypes()).map(|s| (*s, super::subtype_word(*s).to_string())).collect();
            if !subtypes.is_empty() {
                egui::CollapsingHeader::new(RichText::new(t("arch.kinds_of_these", "Of these kinds")).size(12.0)).id_salt((salt, "subtypes")).default_open(!w.subtypes.is_empty()).show(ui, |ui| chips(ui, &subtypes, &mut w.subtypes));
            }
            let mut side = w.external;
            let any = [(None, t("arch.inside_or_out", "Ours and others'").to_string()), (Some(false), t("arch.only_ours", "Only ours").into()), (Some(true), t("arch.only_external", "Only external").into())];
            if let Some(x) = pick(ui, &format!("{salt} external"), t("arch.external", "External"), &side, &any) {
                side = x;
            }
            w.external = side;
            ui.checkbox(&mut w.used_from_outside, t("arch.used_from_outside", "Only what people or others use"));
            let names = |k: Kind| -> Vec<(Id, String)> {
                match k {
                    Kind::Tag => tag_names(m),
                    Kind::Domain => m.domains.values().map(|x| (x.id.clone(), x.name.clone())).collect(),
                    Kind::Team => m.teams.values().map(|x| (x.id.clone(), x.name.clone())).collect(),
                    Kind::Technology => m.technologies.values().map(|x| (x.id.clone(), x.name.clone())).collect(),
                    _ => vec![],
                }
            };
            for (kind, label, l) in [
                (Kind::Tag, t("arch.with_tag", "With a tag…"), &mut w.tags), (Kind::Domain, t("arch.in_domain", "In a domain…"), &mut w.domains), (Kind::Team, t("arch.owned_by_team", "Owned by a team…"), &mut w.teams),
                (Kind::Technology, t("arch.made_with_one", "Made with…"), &mut w.technologies),
            ] {
                let all = names(kind);
                if !all.is_empty() || !l.is_empty() {
                    chosen(ui, &format!("{salt} {kind:?}"), label, l, &all);
                }
            }
            let groups: Vec<(Id, String)> = m.objects.values().filter(|o| o.kind == Group).map(|o| (o.id.clone(), o.name.clone())).collect();
            if !groups.is_empty() || !w.groups.is_empty() {
                chosen(ui, &format!("{salt} groups"), t("arch.in_group", "In a group…"), &mut w.groups, &groups);
            }
            if w.objects.is_empty() {
                // the list of all objects is long, so it's only made when it's opened
                let open = ui.data(|d| d.get_temp::<bool>(egui::Id::unique((salt, "objects")))).unwrap_or(false);
                if !open && ui.small_button(t("arch.only_in_these", "Only these and what's in them…")).clicked() {
                    ui.data_mut(|d| d.insert_temp(egui::Id::unique((salt, "objects")), true));
                }
                if open {
                    chosen(ui, &format!("{salt} objects"), t("arch.choose_object", "Choose an object"), &mut w.objects, &object_names(m));
                }
            } else {
                chosen(ui, &format!("{salt} objects"), t("arch.choose_object", "Choose an object"), &mut w.objects, &object_names(m));
            }
            text_field(ui, t("arch.with_name", "With something in the name, as a regular expression"), &mut w.name, "");
        });
    }

    /// What the rule finds now, as it's written here.
    fn rule_preview(&mut self, ui: &mut Ui, m: &Model, o: &Outcome, e: &Editing) {
        let Check::Known(what) = &e.rule.check else { return };
        head(ui, t("arch.finds_now", "What it finds now"));
        let mut shown: Vec<Breach> = vec![];
        if what.is_of_code() {
            let same = e.rule.check == e.was.check && e.id.is_some();
            match e.id.as_ref().and_then(|i| o.states.get(i)).filter(|_| same) {
                Some(State::NoCode) | None => {
                    ui.label(RichText::new(t("arch.finds_code", "It's about files. Save it, and look at the code.")).size(12.5).weak());
                    return;
                }
                _ => shown.extend(o.breaches.iter().filter(|b| Some(&b.rule) == e.id.as_ref()).cloned()),
            }
        } else {
            let Some(g) = self.session().map(|s| s.graph().clone()) else { return };
            let print = json!([e.rule.check, e.rule.except, e.rule.off]).to_string();
            if self.architecture.rules.preview.as_ref().is_none_or(|p| !Arc::ptr_eq(&p.0, &g) || p.1 != print) {
                // only this one, in a model that's else the same
                let mut one = m.clone();
                let l = Arc::make_mut(&mut one.landscape);
                l.rules = BTreeMap::from([("this".to_string(), Rule { off: false, ..e.rule.clone() })]);
                let found = Arc::new(check_model(&one, &g, &self.shared_verdicts()));
                let mut w = (**what).clone();
                let counts = w.which_mut().iter().map(|w| if **w == Which::default() { usize::MAX } else { count(m, &g, w) }).collect();
                self.architecture.rules.preview = Some((g, print, found, counts));
            }
            let Some((_, _, found, counts)) = &self.architecture.rules.preview else { return };
            if let [n] = counts[..] && n != usize::MAX {
                ui.label(RichText::new(fill("arch.about_n", "It's about {n} things", &[("n", &n.to_string())])).size(12.0).weak());
            }
            shown.extend(found.breaches.iter().cloned());
        }
        let open: Vec<&Breach> = shown.iter().filter(|b| b.except.is_none()).collect();
        if open.is_empty() {
            ui.label(RichText::new(t("arch.finds_nothing", "Nothing. It's kept.")).size(13.0));
            return;
        }
        ui.label(RichText::new(if open.len() == 1 { t("arch.rule_broken_once", "Broken once").to_string() } else { fill("arch.rule_broken", "Broken {n} times", &[("n", &open.len().to_string())]) }).strong());
        for b in open.iter().take(8) {
            let line = b.file.as_ref().and_then(|f| f.2).map(|l| format!(", {}", fill("arch.line_number", "line {number}", &[("number", &l.to_string())]))).unwrap_or_default();
            wrapped(ui, &format!("·  {}{line}", said(&b.text)), |t| t.size(12.5));
        }
        if open.len() > 8 {
            ui.label(RichText::new(fill("arch.n_more", "{n} more", &[("n", &(open.len() - 8).to_string())])).size(12.0).weak());
        }
    }

    fn rule_exceptions(&mut self, ui: &mut Ui, m: &Model, id: &Id, r: &Rule) {
        if r.except.is_empty() {
            return;
        }
        head(ui, t("arch.exceptions", "Exceptions"));
        let mut gone = None;
        for (k, x) in &r.except {
            let name = if m.objects.contains_key(k) { m.path_of(k) } else if m.connections.contains_key(k) { connection_name(m, k) } else if r.is_of_code() { k.clone() } else { t("arch.rule_gone", "something that's gone").into() };
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                ui.vertical(|ui| {
                    ui.set_width(ui.available_width() - 30.0);
                    wrapped(ui, &name, |t| t.size(13.0));
                    wrapped(ui, &x.reason, |t| t.size(12.0).weak());
                });
                if icon_button(ui, icons::CLOSE, &fill("arch.end_exception", "End the exception for {name}", &[("name", &name)]), false, true, 22.0, "").clicked() {
                    gone = Some(k.clone());
                }
            });
        }
        if let Some(k) = gone {
            self.patch_landscape("End an exception", json!({ "rules": { id.clone(): { "except": { k: null } } } }));
        }
    }
}

enum Act {
    Save,
    Drop,
    Delete,
    Copy,
}

fn tag_names(m: &Model) -> Vec<(Id, String)> {
    m.tags.values().map(|x| (x.id.clone(), format!("{}: {}", m.name_of(Kind::TagGroup, &x.group), x.name))).collect()
}

fn object_names(m: &Model) -> Vec<(Id, String)> {
    m.objects.values().filter(|o| !matches!(o.kind, ObjectKind::Root | ObjectKind::Group) && !o.kind.is_deployed()).map(|o| listed(m, o)).collect()
}

/// Which objects these are, in a few words.
fn which_text(m: &Model, w: &Which) -> String {
    if *w == Which::default() {
        return t("arch.which_any", "everything").into();
    }
    // a kind says it by itself
    let said = |k: &&ObjectKind| !w.subtypes.iter().any(|s| k.subtypes().contains(s));
    let mut out: Vec<String> = w.kinds.iter().filter(said).map(|k| kind_word(*k).to_lowercase()).collect();
    out.extend(w.subtypes.iter().map(|s| super::subtype_word(*s).to_lowercase()));
    out.extend(w.external.map(|x| if x { t("arch.only_external", "Only external") } else { t("arch.only_ours", "Only ours") }.to_lowercase()));
    let names = |k: Kind, l: &[Id]| l.iter().map(|i| m.name_of(k, i)).collect::<Vec<_>>();
    out.extend(names(Kind::Tag, &w.tags));
    out.extend(names(Kind::Object, &w.groups));
    out.extend(names(Kind::Domain, &w.domains));
    out.extend(names(Kind::Team, &w.teams));
    out.extend(names(Kind::Technology, &w.technologies));
    out.extend(names(Kind::Object, &w.objects));
    if !w.name.is_empty() {
        out.push(format!("“{}”", w.name));
    }
    out.extend(w.status.iter().map(|s| super::inspector::status_word(*s).to_lowercase()));
    if out.is_empty() { t("arch.which_usual", "systems, apps, stores and components").into() } else { visual(&out.join(", ")) }
}

/// What a change of a rule looks like as a command, for tests.
#[doc(hidden)]
pub fn rule_command(landscape: &str, id: &str, v: Value) -> Command {
    Command::Patch { kind: Kind::Landscape, id: landscape.into(), fields: fields(json!({ "rules": { id: v } })) }
}
