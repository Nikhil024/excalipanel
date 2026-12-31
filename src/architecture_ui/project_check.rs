//! What a project depends on, by its own files, against what's known and decided here. The files are only read.

use super::inspector::{Picked, head, search_pick};
use super::objects::{all_or, listed, square};
use super::radar::{area_color, verdict_chip};
use super::table::cell;
use super::Page;
use crate::app::{App, Ask};
use crate::architecture::manifests::{self, Check, Checked, Found};
use crate::architecture::radar::{Area, Verdict, area_of_known};
use crate::architecture::{Graph, Id, Kind, ObjectKind, plain_name, technologies};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::model::new_id;
use crate::ui::{bad, first_button, wrapped};
use egui::{Rect, RichText, Sense, Ui, pos2, vec2};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// The files that were looked at, and what came of them.
#[derive(Default)]
pub struct ProjectCheck {
    files: Vec<(String, Result<String, String>)>,
    /// What was chosen, as it's told.
    source: String,
    /// Whether there was more than what's looked at.
    cut: bool,
    made: Option<(Arc<Graph>, String, Arc<Check>)>,
    /// Those that are to be added to an object, by their names.
    pub ticked: BTreeSet<String>,
    pub object: Option<Id>,
    /// Whether those are left out that are only for building and testing.
    without_dev: bool,
}

/// All files in a folder that say what it depends on, and whether there may be more. Links aren't followed.
fn within(folder: &Path) -> (Vec<PathBuf>, bool) {
    let (mut out, mut cut, mut seen) = (vec![], false, 0);
    let mut next = vec![(folder.to_path_buf(), 0)];
    while let Some((dir, deep)) = next.pop() {
        let Ok(all) = std::fs::read_dir(&dir) else { continue };
        let mut all: Vec<_> = all.flatten().collect();
        all.sort_by_key(|e| std::cmp::Reverse(e.file_name()));
        for e in all {
            seen += 1;
            if seen > manifests::MOST_ENTRIES || out.len() > manifests::MOST_FILES {
                return (out, true);
            }
            let Ok(kind) = e.file_type() else { continue };
            let name = e.file_name().to_string_lossy().to_string();
            if kind.is_dir() && manifests::is_looked_into(&name) {
                if deep < manifests::MOST_DEEP { next.push((e.path(), deep + 1)) } else { cut = true }
            } else if kind.is_file() && manifests::kind_of(&name).is_some() {
                out.push(e.path());
            }
        }
    }
    out.sort();
    (out, cut)
}

/// The text of a file, if it isn't too large.
fn text_of(p: &Path) -> Result<String, String> {
    if std::fs::metadata(p).is_ok_and(|m| m.len() > manifests::MOST_BYTES as u64) {
        return Err(format!("it's larger than {} MB", manifests::MOST_BYTES >> 20));
    }
    let b = crate::app::read_file(p).map_err(|e| e.to_string())?;
    String::from_utf8(b).map_err(|_| "it isn't text".into())
}

impl App {
    /// Looks at files, or at all that there are in a folder.
    pub fn check_paths(&mut self, paths: &[PathBuf]) {
        let mut all: Vec<(String, PathBuf)> = vec![];
        let mut cut = false;
        for p in paths {
            // the app's own window has no way to choose a folder, so there it's the one that the file is in
            let folder = if p.is_dir() { Some(p.as_path()) } else { None };
            match folder {
                Some(f) => {
                    let (l, more) = within(f);
                    cut |= more;
                    all.extend(l.into_iter().map(|p| (p.strip_prefix(f).unwrap_or(&p).to_string_lossy().replace('\\', "/"), p.clone())));
                }
                None => all.push((crate::app::file_name(p), p.clone())),
            }
        }
        let source = paths.first().map(|p| crate::app::file_name(p)).unwrap_or_default();
        let files = all.into_iter().take(manifests::MOST_FILES + 1).map(|(name, p)| { let t = text_of(&p); (name, t) }).collect();
        self.check_files(&source, files, cut);
        self.turn_to(Page::Radar);
        self.architecture.radar.how = super::radar::How::Check;
    }

    fn check_files(&mut self, source: &str, files: Vec<(String, Result<String, String>)>, cut: bool) {
        self.architecture.radar.check = ProjectCheck { files, source: source.into(), cut, object: self.architecture.radar.check.object.take(), ..Default::default() };
    }

    /// What came of it, with the model as it is now.
    pub fn checked_project(&mut self) -> Arc<Check> {
        let shared = self.shared_verdicts();
        let Some(s) = self.session() else { return Default::default() };
        let print = shared.iter().map(|(k, v)| format!("{k} {:?} {}", v.ring, v.reason)).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>().join("\n");
        let g = s.graph().clone();
        if let Some((of, p, c)) = &self.architecture.radar.check.made
            && Arc::ptr_eq(of, &g) && *p == print
        {
            return c.clone();
        }
        let m = s.model();
        let decided = |name: &str| -> Option<Verdict> {
            let plain = plain_name(name);
            m.technologies.values().find(|t| plain_name(&t.name) == plain).and_then(|t| t.verdict.clone()).or_else(|| shared.get(&plain).cloned())
        };
        let c = Arc::new(manifests::check(m, &self.architecture.radar.check.files, &decided));
        self.architecture.radar.check.made = Some((g, print, c.clone()));
        c
    }

    pub(super) fn project_check(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            // a page in a browser only gets the files that somebody gives it
            if !crate::IN_A_PAGE && ui.button(t("arch.choose_folder", "Choose a folder…")).clicked() {
                self.ask = Some(Ask::ManifestFolder);
            }
            if ui.button(t("arch.choose_files", "Choose files…")).clicked() {
                self.ask = Some(Ask::Manifests);
            }
            let c = &mut self.architecture.radar.check;
            if !c.files.is_empty() {
                ui.label(RichText::new(visual(&c.source)).strong());
                ui.checkbox(&mut c.without_dev, t("arch.without_dev", "Without what's only for building and testing"));
            }
        });
        ui.add_space(4.0);
        let c = &self.architecture.radar.check;
        if c.files.is_empty() {
            ui.add_space(40.0);
            ui.vertical_centered(|ui| {
                ui.set_max_width(560.0);
                let nothing = !c.source.is_empty();
                let title = if nothing { t("arch.no_manifests", "There's no such file in it") } else { t("arch.check_title", "What does a project depend on?") };
                ui.label(RichText::new(title).size(17.0));
                let about = t("arch.check_about", "Choose the folder of a project, or some of its files. They're only read, and only here: nothing is run, sent or fetched. You see what's on hold, what isn't known yet, and can add what's used to an object.");
                ui.label(RichText::new(about).weak());
                ui.add_space(4.0);
                ui.label(RichText::new("package.json, Cargo.toml, go.mod, requirements.txt, pyproject.toml, pom.xml, build.gradle, *.csproj, Gemfile, composer.json").size(12.0).weak());
            });
            return;
        }
        self.split(ui, Self::checked_list, Self::check_pane);
    }

    fn checked_list(&mut self, ui: &mut Ui) {
        let c = self.checked_project();
        let without = self.architecture.radar.check.without_dev;
        let shown: Vec<&Checked> = c.all.iter().filter(|x| !without || !x.is_dev()).collect();
        let part = |f: &dyn Fn(&Checked) -> bool| shown.iter().copied().filter(|x| f(x)).collect::<Vec<_>>();
        let hold = part(&|x| x.is_on_hold());
        let decided = part(&|x| x.verdict.is_some() && !x.is_on_hold());
        let here = part(&|x| x.verdict.is_none() && matches!(x.found, Found::Here(_)));
        let known = part(&|x| x.verdict.is_none() && matches!(x.found, Found::Known(_)));
        let unknown = part(&|x| x.verdict.is_none() && x.found == Found::Unknown);
        let numbers = [("hold", hold.len().to_string()), ("known", (shown.len() - unknown.len()).to_string()), ("unknown", unknown.len().to_string()), ("files", c.files.iter().filter(|f| f.problem.is_none()).count().to_string())];
        let numbers: Vec<(&str, &str)> = numbers.iter().map(|(a, b)| (*a, b.as_str())).collect();
        ui.horizontal_wrapped(|ui| {
            if !hold.is_empty() {
                ui.label(RichText::new(fill("arch.n_on_hold", "On hold: {hold}", &numbers)).color(bad(ui)).strong());
            } else {
                ui.label(RichText::new(t("arch.none_on_hold", "Nothing is on hold")).strong());
            }
            ui.label(RichText::new(fill("arch.check_counts", "Known: {known}, not known: {unknown}, in {files} files", &numbers)).weak());
        });
        if self.architecture.radar.check.cut || c.cut {
            ui.label(RichText::new(t("arch.check_cut", "There's more than what's looked at. Choose a smaller folder, or some files, to see the rest.")).size(12.0).weak());
        }
        let groups = [
            (t("arch.on_hold", "On hold"), hold), (t("arch.decided", "Decided"), decided), (t("arch.in_landscape", "In this landscape"), here),
            (t("arch.in_catalog", "Known by the app, not in this landscape"), known), (t("arch.not_known", "Not known"), unknown),
        ];
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            for (title, l) in groups.into_iter().filter(|g| !g.1.is_empty()) {
                ui.add_space(7.0);
                ui.label(RichText::new(format!("{title} ({})", l.len())).size(12.5).strong());
                for x in l {
                    self.checked_row(ui, x);
                }
            }
            for f in c.files.iter().filter(|f| f.problem.is_some()) {
                ui.add_space(4.0);
                let text = fill("arch.unread", "{file} couldn't be read: {why}", &[("file", &f.file), ("why", f.problem.as_deref().unwrap_or_default())]);
                ui.label(RichText::new(visual(&text)).size(12.0).color(bad(ui)));
            }
            ui.add_space(12.0);
        });
    }

    fn checked_row(&mut self, ui: &mut Ui, x: &Checked) {
        let on = self.architecture.radar.check.ticked.contains(&x.name);
        let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width() - 6.0, 25.0), if self.view { Sense::hover() } else { Sense::click() });
        let first = &x.needs[0];
        let what = if matches!(x.found, Found::Unknown) || x.needs.len() == 1 && plain_name(&first.name) == plain_name(&x.name) {
            format!("{}  {}", first.version, first.file)
        } else {
            let mut l: Vec<&str> = x.needs.iter().map(|n| n.name.as_str()).collect();
            l.dedup();
            format!("{}  ·  {}", l.join(", "), first.file)
        };
        let mut label = format!("{}, {}", x.name, what.trim());
        if let Some(v) = &x.verdict {
            label += &format!(", {}", super::radar::ring_word(v.ring));
        }
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, !self.view, on, &label));
        let v = ui.visuals().clone();
        if on || resp.hovered() || resp.has_focus() {
            ui.painter().rect_filled(r, 5.0, if on { v.widgets.active.bg_fill } else { v.widgets.inactive.bg_fill });
        }
        if !self.view {
            let b = square(r.left() + 12.0, r, 13.0);
            ui.painter().rect_stroke(b, 3.0, v.widgets.inactive.fg_stroke, egui::StrokeKind::Inside);
            if on {
                icons::paint(ui.painter(), b.shrink(1.0), icons::TICK, v.text_color(), 1.8);
            }
        }
        let icon = square(r.left() + 33.0, r, 17.0);
        let tech = match &x.found {
            Found::Here(t) => self.session().and_then(|s| s.model().technologies.get(t).map(|t| (**t).clone())),
            Found::Known(k) => technologies::find(k).map(|k| k.record(Id::new())),
            Found::Unknown => None,
        };
        match tech.and_then(|t| self.technology_icon(ui.ctx(), &t)) {
            Some(i) => i.paint(ui.painter(), icon, true),
            None => {
                let area = if let Found::Known(k) = &x.found { technologies::find(k).map(area_of_known) } else { None };
                ui.painter().circle_filled(icon.center(), 3.5, area.map_or(v.weak_text_color(), |a: Area| area_color(a, v.dark_mode)));
            }
        }
        let names = Rect::from_min_max(pos2(r.left() + 48.0, r.top()), pos2(r.left() + 48.0 + (r.width() * 0.34).max(90.0), r.bottom()));
        cell(ui.painter(), names, &visual(&x.name), v.text_color(), 13.0);
        let chip = if x.verdict.is_some() { 74.0 } else { 0.0 };
        let dev = if x.is_dev() { 62.0 } else { 0.0 };
        if chip > 0.0 {
            verdict_chip(ui, Rect::from_min_max(pos2(r.right() - chip, r.top()), pos2(r.right() + 6.0, r.bottom())), x.verdict.as_ref(), self.prefs.dark);
        }
        if dev > 0.0 {
            let at = Rect::from_min_max(pos2(r.right() - chip - dev, r.top()), pos2(r.right() - chip, r.bottom()));
            cell(ui.painter(), at, t("arch.only_dev", "for tests"), v.weak_text_color(), 11.5);
        }
        cell(ui.painter(), Rect::from_min_max(pos2(names.right() + 8.0, r.top()), pos2(r.right() - chip - dev - 6.0, r.bottom())), &visual(what.trim()), v.weak_text_color(), 12.0);
        let resp = match &x.verdict {
            Some(v) if !v.reason.is_empty() => resp.on_hover_text(visual(&v.reason)),
            _ => resp,
        };
        if resp.clicked() {
            let l = &mut self.architecture.radar.check.ticked;
            if !l.remove(&x.name) {
                l.insert(x.name.clone());
            }
        }
    }

    /// Where those that are ticked go to.
    fn check_pane(&mut self, ui: &mut Ui) {
        let c = self.checked_project();
        head(ui, t("arch.looked_at", "Looked at"));
        for f in c.files.iter().take(40) {
            let about = f.ecosystem.map_or("", |e| e.name());
            let text = format!("{}  ·  {about} {}", f.file, if f.problem.is_none() { f.needs.to_string() } else { "–".into() });
            ui.add(egui::Label::new(RichText::new(visual(&text)).size(12.0)).truncate());
        }
        if self.view {
            return;
        }
        head(ui, t("arch.add_to_object", "Add to an object"));
        wrapped(ui, t("arch.add_to_object_about", "Tick what an object is made with. What this landscape doesn't have yet is added along with it."), |t| t.size(12.0).weak());
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        let own = |o: &&Arc<crate::architecture::Object>| matches!(o.kind, ObjectKind::System | ObjectKind::App | ObjectKind::Store | ObjectKind::Component | ObjectKind::Code);
        let k = &mut self.architecture.radar.check;
        k.object = k.object.take().filter(|o| m.objects.contains_key(o));
        let all = all_or(ui, k.object.as_ref(), || m.objects.values().filter(own).map(|o| listed(&m, o)).collect());
        match search_pick(ui, "check object", t("arch.which_object", "Object"), k.object.as_ref(), t("arch.choose_object", "Choose an object"), all, false) {
            Some(Picked::One(o)) => k.object = Some(o),
            Some(Picked::Nothing) => k.object = None,
            _ => {}
        }
        let main = c.all.iter().filter(|x| !matches!(x.found, Found::Unknown) && !x.is_dev() && !x.is_on_hold());
        let main: BTreeSet<String> = main.map(|x| x.name.clone()).collect();
        if !main.is_subset(&k.ticked) && ui.button(RichText::new(t("arch.tick_known", "Tick all that's known")).size(12.5)).clicked() {
            k.ticked.extend(main);
        }
        let ticked: Vec<&Checked> = c.all.iter().filter(|x| k.ticked.contains(&x.name)).collect();
        let object = k.object.clone();
        ui.add_space(4.0);
        let label = fill("arch.add_ticked", "Add {n} to it", &[("n", &ticked.len().to_string())]);
        let ready = object.is_some() && !ticked.is_empty();
        let go = ui.add_enabled_ui(ready, |ui| first_button(ui, &label, vec2(ui.available_width(), 28.0)).clicked()).inner;
        if let Some(o) = object.filter(|_| go) {
            let commands = manifests::taken(&m, &o, &ticked, &mut new_id);
            let name = m.name_of(Kind::Object, &o);
            if commands.is_empty() {
                self.tell(fill("arch.has_all", "{name} has all of these already", &[("name", &name)]));
            } else if self.carry_out(&format!("Say what {name} is made with"), commands) {
                self.architecture.radar.check.ticked.clear();
                self.tell(fill("arch.were_added", "Added to {name}", &[("name", &name)]));
            }
        }
        if let Some(o) = self.architecture.radar.check.object.clone() {
            if Self::way(ui, Page::Objects.icon(), t("arch.show_object", "Show the object"), true) {
                self.show_row(Kind::Object, &o);
            }
        }
    }
}
