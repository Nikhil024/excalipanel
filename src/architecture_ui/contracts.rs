//! The page with the contracts of interfaces: a list, and what's in the one that's chosen, to be read without a network.

use super::inspector::{head, pick};
use super::objects::{at_right, looker, narrow, nothing_here};
use super::table::{cell, ground};
use super::written::Line;
use super::{App, fields};
use crate::app::Ask;
use crate::architecture::contracts::compare::{Comparison, Weight, compare};
use crate::architecture::contracts::{self, Field, Item, Outline, Trouble, Way};
use crate::architecture::history::How;
use crate::architecture::{Address, Command, Contract, ContractKind, Id, Kind, MOST_WRITTEN, Record, Showing, links, plain_name};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::model::{new_id, now_ms};
use crate::ui::{accent, bad, first_button, icon_button, wrapped};
use egui::{FontId, Rect, RichText, Sense, Ui, pos2, vec2};
use serde_json::json;
use std::path::Path;
use std::sync::Arc;

pub(super) const CONTRACT: &str = "M5 2.5 L13 2.5 L16 5.5 L16 17.5 L5 17.5 Z M12.5 2.5 L12.5 6 L16 6 M9 9 L7 11 L9 13 M12 9 L14 11 L12 13";

/// How many fields are written below each other. A type with more is one that nobody reads as a whole.
const MOST_SHOWN: usize = 500;
/// Beyond this a text isn't typed in, as each letter would take too long.
const MOST_TYPED: usize = 200_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Tab {
    #[default]
    Contents,
    Text,
    Changes,
    About,
}

/// What a contract is compared with.
#[derive(Clone, Debug, PartialEq)]
pub enum Against {
    Version(Id),
    /// How it is now, while a version or a proposal is shown.
    Now,
    File { name: String, text: String },
}

/// What's open of what's in a contract.
#[derive(Clone, Debug, PartialEq)]
pub enum Part {
    Item(usize, usize),
    Type(String),
}

type Read = Arc<Result<Outline, Trouble>>;
type Told = Arc<Result<Comparison, Trouble>>;
/// What a contract can be compared with, and what that's called.
type Others = Vec<(Against, String)>;

#[derive(Default)]
pub struct ContractsPage {
    pub search: String,
    pub kind: Option<ContractKind>,
    pub chosen: Option<Id>,
    pub tab: Tab,
    /// What's looked for in the contract itself.
    pub find: String,
    pub open: Option<Part>,
    /// What was open before, to go back to.
    pub(super) trail: Vec<Part>,
    pub against: Option<Against>,
    pub(super) read: Option<(ContractKind, String, Read)>,
    pub(super) compared: Option<(Arc<Contract>, Against, Told)>,
    /// Versions with another text of one, for a contract and a state.
    pub(super) others: Option<((Id, u64, u64), Others)>,
    pub(super) lines: Option<(String, Vec<String>)>,
}

/// In a few words what a text came to.
pub(super) fn told(r: &Result<Outline, Trouble>) -> String {
    match r {
        Ok(o) => {
            let n = [("n", o.items().to_string()), ("m", o.types.len().to_string())];
            let v: Vec<(&str, &str)> = n.iter().map(|(k, v)| (*k, v.as_str())).collect();
            [visual(&o.language), fill("arch.contract_has", "Operations: {n}, types: {m}", &v)].join("\n")
        }
        Err(e) => trouble_text(e),
    }
}

fn trouble_text(e: &Trouble) -> String {
    match e.line {
        Some(n) => fill("arch.cant_read_line", "It can't be read. {why}, in line {n}.", &[("why", &e.why), ("n", &n.to_string())]),
        None => fill("arch.cant_read_it", "It can't be read. {why}.", &[("why", &e.why)]),
    }
}

fn verb_color(verb: &str) -> &'static str {
    match verb {
        "GET" | "query" | "sends" | "HEAD" | "OPTIONS" => "#1971c2",
        "POST" | "mutation" | "rpc" | "tool" => "#2f9e44",
        "PUT" | "PATCH" | "subscription" | "receives" => "#c65102",
        "DELETE" => "#c92a2a",
        _ => "#6741d9",
    }
}

pub(super) fn weight_color(w: Weight) -> &'static str {
    match w {
        Weight::Breaks => "#c92a2a",
        Weight::Look => "#c65102",
        Weight::Fine => "#2f9e44",
    }
}

fn weight_word(w: Weight) -> &'static str {
    match w {
        Weight::Breaks => t("arch.weight_breaks", "Breaks others"),
        Weight::Look => t("arch.weight_look", "Worth a look"),
        Weight::Fine => t("arch.weight_fine", "Does no harm"),
    }
}

/// The text of a file, if it isn't too large.
pub(super) fn text_of(p: &Path) -> Result<String, String> {
    if std::fs::metadata(p).is_ok_and(|m| m.len() > MOST_WRITTEN as u64) {
        return Err(fill("arch.file_too_large", "It's larger than {n} MB", &[("n", &(MOST_WRITTEN >> 20).to_string())]));
    }
    let b = crate::app::read_file(p).map_err(|e| e.to_string())?;
    if b.len() > MOST_WRITTEN {
        return Err(fill("arch.file_too_large", "It's larger than {n} MB", &[("n", &(MOST_WRITTEN >> 20).to_string())]));
    }
    String::from_utf8(b).map_err(|_| t("arch.isnt_text", "It isn't text").into())
}

/// The same fields. If it's only one of a type with a name, with what that has in it, as that's what one wants to know.
fn with_what_it_is<'a>(o: &Outline, all: &'a [Field]) -> std::borrow::Cow<'a, [Field]> {
    if let [f] = all
        && f.inside.is_empty()
        && let Some(t) = f.of.first().and_then(|n| o.types.get(n)).filter(|t| !t.fields.is_empty())
    {
        return vec![Field { inside: t.fields.iter().take(MOST_SHOWN).cloned().collect(), ..f.clone() }].into();
    }
    all.into()
}

impl App {
    // --------------------------------------------------------------------- making

    /// Starts one without a text, that an object offers if one is given.
    pub fn new_contract(&mut self, by: Option<Id>) {
        let c = Contract { id: new_id(), name: t("arch.untitled_contract", "Untitled contract").into(), providers: by.into_iter().collect(), ..Default::default() };
        self.put_contract(c);
        self.architecture.contracts.tab = Tab::About;
    }

    fn put_contract(&mut self, c: Contract) {
        let id = c.id.clone();
        if self.carry_out(&format!("Add {}", c.name), vec![Command::Put { record: Record::Contract(Arc::new(c)) }]) {
            self.show_written(Kind::Contract, &id);
        }
    }

    /// How a file is noted down, so that it's found again: beside the project's file if it's in there. On a server only its name is, as
    /// others have nothing of the rest.
    fn noted_path(&self, p: &Path) -> String {
        let s = self.session();
        if crate::IN_A_PAGE || s.is_some_and(|s| s.mirror().is_some()) {
            return crate::app::file_name(p);
        }
        let folder = s.and_then(|s| s.path.as_deref()).and_then(Path::parent);
        let near = folder.and_then(|f| p.strip_prefix(f).ok());
        near.unwrap_or(p).to_string_lossy().replace('\\', if near.is_some() { "/" } else { "\\" })
    }

    /// Where the file is that a contract is read from. Only one within the project's own folder, or that was chosen here since the app was
    /// started: others may have written the project, and mustn't have it read something else.
    fn file_to_read(&self, file: &str) -> Option<std::path::PathBuf> {
        if crate::IN_A_PAGE {
            return None;
        }
        let project = self.session()?.path.clone();
        let folder = project.as_deref().and_then(Path::parent);
        let p = links::full_path(file, project.as_deref())?;
        // by how it's written first, as looking whether a file is there already tells another computer that somebody asks
        if !folder.is_some_and(|f| p.starts_with(f)) && !self.architecture.known_files.contains(&p) {
            return None;
        }
        let p = p.canonicalize().ok().filter(|p| p.is_file())?;
        let within = folder.and_then(|f| f.canonicalize().ok()).is_some_and(|f| p.starts_with(f));
        (within || self.architecture.known_files.contains(&p)).then_some(p)
    }

    fn know_file(&mut self, p: &Path) {
        self.architecture.known_files.extend(p.canonicalize());
        self.architecture.known_files.insert(p.to_path_buf());
    }

    /// Takes in a contract from a file. What it's called and where it answers is said in it.
    pub(crate) fn contract_from(&mut self, p: &Path) {
        self.know_file(p);
        let name = crate::app::file_name(p);
        let text = match text_of(p) {
            Ok(t) => t,
            Err(e) => return self.tell(fill("arch.cant_read_file", "{name} can't be read: {why}", &[("name", &name), ("why", &e)])),
        };
        let kind = contracts::guess(&text, &name);
        let told = kind.and_then(|k| contracts::read(k, &text).ok()).unwrap_or_default();
        let stem = name.rsplit_once('.').map_or(name.as_str(), |s| s.0).to_string();
        let servers = told.servers.iter().filter(|s| links::target(&s.0) != links::Target::Refused && s.0.contains("://")).take(10);
        let c = Contract {
            id: new_id(),
            name: if told.title.trim().is_empty() { stem } else { told.title.trim().chars().take(120).collect() },
            kind: kind.unwrap_or_default(),
            version: told.version.chars().take(60).collect(),
            servers: servers.map(|(url, about)| Address { url: url.clone(), description: about.clone(), extra: Default::default() }).collect(),
            text,
            file: self.noted_path(p),
            read: now_ms(),
            ..Default::default()
        };
        self.put_contract(c);
        if kind.is_none() {
            self.tell(t("arch.unknown_contract", "Nothing in it says what kind of a contract it is. Choose that below About"));
            self.architecture.contracts.tab = Tab::About;
        }
    }

    /// Holds another text against the one that's there. It only takes its place if somebody says so.
    pub(crate) fn contract_against(&mut self, p: &Path) {
        self.know_file(p);
        let name = crate::app::file_name(p);
        match text_of(p) {
            Ok(text) => {
                let name = self.noted_path(p);
                let c = &mut self.architecture.contracts;
                (c.against, c.tab) = (Some(Against::File { name, text }), Tab::Changes);
            }
            Err(e) => self.tell(fill("arch.cant_read_file", "{name} can't be read: {why}", &[("name", &name), ("why", &e)])),
        }
    }

    /// Reads the file of a contract again, if it's still where it was.
    pub fn read_contract_again(&mut self, id: &str) {
        self.settle();
        let Some(c) = self.session().and_then(|s| s.model().contracts.get(id).cloned()) else { return };
        let Some(p) = self.file_to_read(&c.file) else {
            // it's elsewhere on this computer, so somebody has to say where
            self.ask = Some(Ask::ContractAgainst);
            return;
        };
        match text_of(&p) {
            Ok(text) if text == c.text => self.tell(t("arch.file_is_same", "The file says the same as what's here")),
            Ok(text) => {
                let x = &mut self.architecture.contracts;
                (x.against, x.tab) = (Some(Against::File { name: c.file.clone(), text }), Tab::Changes);
            }
            Err(e) => self.tell(fill("arch.cant_read_file", "{name} can't be read: {why}", &[("name", &c.file), ("why", &e)])),
        }
    }

    // ---------------------------------------------------------------------- the page

    pub(super) fn contracts_page(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            looker(ui, &mut self.architecture.contracts.search, t("arch.search_contracts", "Search contracts..."));
            let kinds = ContractKind::ALL.iter().map(|k| (*k, k.name().to_string())).collect();
            narrow(ui, "f contract", t("arch.contract_kind_filter", "Filter by kind"), &mut self.architecture.contracts.kind, t("arch.any_kind", "Any kind"), kinds, 120.0);
            if !self.view {
                at_right(ui, 250.0, |ui| {
                    if first_button(ui, t("arch.contract_from_file", "From a file…"), vec2(120.0, 28.0)).clicked() {
                        self.ask = Some(Ask::Contract);
                    }
                    if ui.add(egui::Button::new(t("arch.new_contract", "New contract")).min_size(vec2(110.0, 28.0))).clicked() {
                        self.new_contract(None);
                    }
                });
            }
        });
        ui.add_space(4.0);
        self.list_and_page(ui, 300.0, Self::contract_list, Self::about_contract);
    }

    fn contract_list(&mut self, ui: &mut Ui) {
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        let page = &self.architecture.contracts;
        let wanted = plain_name(&page.search);
        let words: Vec<&str> = wanted.split_whitespace().collect();
        let names = |l: &[Id]| l.iter().map(|o| m.name_of(Kind::Object, o)).collect::<Vec<_>>().join(", ");
        let mut rows: Vec<Line> = m.contracts.values().filter(|c| page.kind.is_none_or(|k| k == c.kind)).filter_map(|c| {
            let by = names(&c.providers);
            let text = plain_name(&format!("{} {} {} {by} {} {}", c.name, c.version, c.kind.name(), names(&c.consumers), c.description));
            words.iter().all(|w| text.contains(w)).then(|| Line {
                id: c.id.clone(),
                icon: CONTRACT,
                name: if c.version.is_empty() { c.name.clone() } else { format!("{} {}", c.name, c.version) },
                about: if by.is_empty() { t("arch.nobody_offers", "Nobody offers it yet").into() } else { fill("arch.offered_by", "Offered by {names}", &[("names", &by)]) },
                word: c.kind.name().into(),
            })
        }).collect();
        rows.sort_by_cached_key(|r| (plain_name(&r.name), r.id.clone()));
        if rows.is_empty() {
            let about = (t("arch.no_contracts", "No contracts yet"), t("arch.no_contracts_about", "Take in an OpenAPI, AsyncAPI, GraphQL or .proto file, or the tools of an MCP server, and say who offers and who uses it."));
            if nothing_here(ui, m.contracts.is_empty(), about) {
                self.architecture.contracts = ContractsPage::default();
            }
            return;
        }
        if let Some(id) = self.line_list(ui, "contracts", &rows, self.architecture.contracts.chosen.clone().as_ref()) {
            self.settle();
            let c = &mut self.architecture.contracts;
            *c = ContractsPage { search: std::mem::take(&mut c.search), kind: c.kind, tab: if c.tab == Tab::Changes { Tab::Contents } else { c.tab }, chosen: Some(id), ..Default::default() };
        }
    }

    /// What's in a contract, read once for each text.
    pub fn contract_read(&mut self, c: &Contract) -> Read {
        if let Some((_, _, r)) = self.architecture.contracts.read.as_ref().filter(|r| r.0 == c.kind && r.1 == c.text) {
            return r.clone();
        }
        let r = Arc::new(c.outline());
        self.architecture.contracts.read = Some((c.kind, c.text.clone(), r.clone()));
        r
    }

    fn about_contract(&mut self, ui: &mut Ui) {
        let chosen = self.architecture.contracts.chosen.clone();
        let Some(c) = chosen.and_then(|c| self.session()?.model().contracts.get(&c).cloned()) else {
            ui.add_space(30.0);
            ui.label(RichText::new(t("arch.choose_contract", "Click a contract to read it.")).weak());
            return;
        };
        ui.horizontal(|ui| {
            ui.add(egui::Label::new(RichText::new(visual(&c.name)).size(18.0)).truncate());
            ui.label(RichText::new(visual(&c.version)).weak());
        });
        ui.horizontal(|ui| {
            let tabs = [(Tab::Contents, t("arch.contract_contents", "Contents")), (Tab::Text, t("arch.contract_as_text", "Text")), (Tab::Changes, t("arch.contract_changes", "What changed")), (Tab::About, t("arch.contract_about", "About"))];
            for (tab, word) in tabs {
                if ui.selectable_label(self.architecture.contracts.tab == tab, word).clicked() {
                    self.settle();
                    self.architecture.contracts.tab = tab;
                }
            }
            if !c.file.is_empty() && !self.view {
                at_right(ui, 120.0, |ui| {
                    if ui.button(RichText::new(t("arch.read_again", "Read it again")).size(12.5)).on_hover_text(visual(&c.file)).clicked() {
                        self.read_contract_again(&c.id);
                    }
                });
            }
        });
        ui.separator();
        match self.architecture.contracts.tab {
            Tab::Contents => self.contract_contents(ui, &c),
            Tab::Text => self.contract_text(ui, &c),
            Tab::Changes => self.contract_changes(ui, &c),
            Tab::About => {
                egui::ScrollArea::vertical().id_salt("about contract").auto_shrink(false).show(ui, |ui| {
                    ui.set_width((ui.available_width() - 14.0).min(560.0));
                    ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                    self.contract_facts(ui, &c);
                });
            }
        }
    }

    // ---------------------------------------------------------------------- what's in it

    fn contract_contents(&mut self, ui: &mut Ui, c: &Arc<Contract>) {
        if c.is_empty() {
            ui.add_space(24.0);
            ui.label(t("arch.contract_empty", "There's no text of it yet."));
            if !self.view && ui.button(t("arch.contract_write", "Write or paste it…")).clicked() {
                self.write_field(Kind::Contract, &c.id, "text");
            }
            return;
        }
        let read = self.contract_read(c);
        let o = match &*read {
            Ok(o) => o,
            Err(e) => {
                ui.colored_label(bad(ui), trouble_text(e));
                ui.label(RichText::new(t("arch.as_text_then", "So it's shown as it's written.")).weak());
                ui.add_space(4.0);
                return self.source_view(ui, &c.text);
            }
        };
        self.outline_view(ui, o);
    }

    /// What's in an outline: a list on the left, and the one that's open beside it.
    fn outline_view(&mut self, ui: &mut Ui, o: &Outline) {
        let all = ui.available_rect_before_wrap();
        let wide = (all.width() * 0.4).clamp(170.0, 340.0);
        let left = all.with_max_x(all.left() + wide);
        let right = all.with_min_x(all.left() + wide + 18.0);
        ui.painter().vline(left.right() + 9.0, all.y_range(), ui.visuals().widgets.noninteractive.bg_stroke);
        ui.scope_builder(egui::UiBuilder::new().max_rect(left).id_salt("outline"), |ui| self.outline_list(ui, o));
        ui.scope_builder(egui::UiBuilder::new().max_rect(right).id_salt("open part"), |ui| {
            egui::ScrollArea::vertical().id_salt("part").auto_shrink(false).show(ui, |ui| {
                ui.set_width(ui.available_width() - 12.0);
                ui.spacing_mut().item_spacing.y = 5.0;
                match self.architecture.contracts.open.clone() {
                    Some(Part::Item(g, i)) if o.groups.get(g).is_some_and(|g| i < g.items.len()) => self.show_operation(ui, o, &o.groups[g].items[i]),
                    Some(Part::Type(n)) if o.types.contains_key(&n) => self.show_type(ui, o, &n),
                    _ => self.show_front(ui, o),
                }
                ui.add_space(12.0);
            });
        });
    }

    fn outline_list(&mut self, ui: &mut Ui, o: &Outline) {
        enum Row<'a> {
            Head(&'a str, usize),
            Item(usize, usize),
            Type(&'a str),
        }
        crate::ui::search_box(ui, &mut self.architecture.contracts.find, t("arch.find_in_contract", "Find in it..."), ui.available_width() - 8.0);
        ui.add_space(3.0);
        let find = self.architecture.contracts.find.trim().to_lowercase();
        let mut rows: Vec<Row> = vec![];
        let found = o.find(&find);
        for (g, group) in o.groups.iter().enumerate() {
            let own: Vec<usize> = found.iter().filter(|f| f.0 == g).map(|f| f.1).collect();
            if own.is_empty() {
                continue;
            }
            rows.push(Row::Head(if group.name.is_empty() { t("arch.operations", "Operations") } else { &group.name }, own.len()));
            rows.extend(own.into_iter().map(|i| Row::Item(g, i)));
        }
        let types: Vec<&str> = o.types.keys().map(String::as_str).filter(|n| find.is_empty() || n.to_lowercase().contains(&find)).collect();
        if !types.is_empty() {
            rows.push(Row::Head(t("arch.types", "Types"), types.len()));
            rows.extend(types.into_iter().map(Row::Type));
        }
        if rows.is_empty() {
            ui.label(RichText::new(t("search.noMatch", "No matches found...")).weak());
        }
        let open = self.architecture.contracts.open.clone();
        let dark = self.prefs.dark;
        let mut go = None;
        ui.spacing_mut().item_spacing.y = 0.0;
        egui::ScrollArea::vertical().id_salt("operations").auto_shrink(false).show_rows(ui, 25.0, rows.len(), |ui, seen| {
            for (n, row) in rows[seen.clone()].iter().enumerate() {
                let (_, r) = ui.allocate_space(vec2(ui.available_width() - 10.0, 25.0));
                let (ink, weak) = (ui.visuals().text_color(), ui.visuals().weak_text_color());
                match row {
                    Row::Head(name, count) => {
                        let w = cell(ui.painter(), r.with_max_x(r.right() - 34.0).with_min_y(r.top() + 4.0), &visual(name), ui.visuals().strong_text_color(), 13.0);
                        cell(ui.painter(), r.with_min_x(r.left() + w + 8.0).with_min_y(r.top() + 4.0), &count.to_string(), weak, 11.5);
                    }
                    Row::Item(g, i) => {
                        let x = &o.groups[*g].items[*i];
                        let part = Part::Item(*g, *i);
                        let resp = ground(ui, r, &format!("{}", seen.start + n), &format!("{} {}", x.verb, x.name), open.as_ref() == Some(&part));
                        let color = super::knowledge::shade(verb_color(&x.verb), dark);
                        let short = x.verb.rsplit(' ').next().unwrap_or_default();
                        let w = cell(ui.painter(), r.with_min_x(r.left() + 6.0).with_max_x(r.left() + 74.0), short, color, 11.0).max(34.0);
                        let name = r.with_min_x(r.left() + w + 14.0).with_max_x(r.right() - 4.0);
                        let long = cell(ui.painter(), name, &visual(&x.name), if x.old { weak } else { ink }, 12.5);
                        if x.old {
                            ui.painter().hline(name.left()..=name.left() + long, name.center().y, egui::Stroke::new(1.0, weak));
                        }
                        let resp = if x.summary.is_empty() { resp } else { resp.on_hover_text(visual(&x.summary)) };
                        if resp.clicked() {
                            go = Some(part);
                        }
                    }
                    Row::Type(name) => {
                        let part = Part::Type(name.to_string());
                        let resp = ground(ui, r, &format!("{}", seen.start + n), name, open.as_ref() == Some(&part));
                        cell(ui.painter(), r.with_min_x(r.left() + 8.0), &visual(name), ink, 12.5);
                        if resp.clicked() {
                            go = Some(part);
                        }
                    }
                }
            }
        });
        if let Some(p) = go {
            self.architecture.contracts.trail.clear();
            self.architecture.contracts.open = Some(p);
        }
    }

    /// What it says about itself as a whole.
    fn show_front(&mut self, ui: &mut Ui, o: &Outline) {
        if !o.title.is_empty() {
            ui.label(RichText::new(visual(&o.title)).size(16.0).strong());
        }
        let line = [o.language.clone(), if o.version.is_empty() { String::new() } else { fill("arch.version_n", "Version {n}", &[("n", &o.version)]) }];
        ui.label(RichText::new(visual(&line.into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join("  ·  "))).weak());
        self.markdown_in(ui, &o.about);
        if !o.servers.is_empty() {
            head(ui, t("arch.servers", "Servers"));
            for (url, about) in o.servers.iter().take(50) {
                ui.add(egui::Label::new(RichText::new(visual(url)).monospace().size(12.5)).wrap());
                if !about.is_empty() {
                    ui.label(RichText::new(visual(about)).size(12.0).weak());
                }
            }
        }
        for n in &o.notes {
            ui.label(RichText::new(visual(n)).size(12.5).weak());
        }
        ui.add_space(6.0);
        ui.label(RichText::new(t("arch.choose_operation", "Choose something on the left to see what it takes and gives.")).size(12.5).weak());
    }

    /// A description, which others wrote. Its links ask before they're opened, and pictures are only links.
    fn markdown_in(&mut self, ui: &mut Ui, text: &str) {
        if text.trim().is_empty() {
            return;
        }
        let blocks = crate::architecture::markdown::parse(text);
        let open = ui.push_id(("text", text.len()), |ui| super::docs::show_blocks(ui, &blocks)).inner;
        ui.spacing_mut().item_spacing.y = 5.0;
        if let Some(l) = open {
            self.ask_open(&l);
        }
    }

    fn way_back(&mut self, ui: &mut Ui) {
        if self.architecture.contracts.trail.is_empty() {
            return;
        }
        if icon_button(ui, icons::CHEVRON_BACK, t("arch.back", "Back"), false, true, 22.0, "").clicked() {
            self.architecture.contracts.open = self.architecture.contracts.trail.pop();
        }
    }

    fn show_operation(&mut self, ui: &mut Ui, o: &Outline, x: &Item) {
        ui.horizontal_wrapped(|ui| {
            self.way_back(ui);
            ui.label(RichText::new(&x.verb).strong().color(super::knowledge::shade(verb_color(&x.verb), self.prefs.dark)));
            ui.add(egui::Label::new(RichText::new(visual(&x.name)).monospace().size(14.0)).wrap());
        });
        if x.old {
            ui.colored_label(super::knowledge::shade("#c65102", self.prefs.dark), t("arch.on_its_way_out", "On its way out"));
        }
        if !x.summary.is_empty() {
            wrapped(ui, &visual(&x.summary), |t| t.strong());
        }
        self.markdown_in(ui, &x.about);
        for (i, p) in x.parts.iter().enumerate() {
            ui.add_space(6.0);
            ui.push_id(i, |ui| {
                ui.horizontal(|ui| {
                    let icon = if p.way == Way::In { icons::ARROW } else { icons::ARROW_BACK };
                    let (r, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
                    icons::paint(ui.painter(), r, icon, ui.visuals().weak_text_color(), 1.3);
                    ui.label(RichText::new(visual(&p.name)).strong());
                });
                if !p.about.is_empty() {
                    wrapped(ui, &visual(&p.about), |t| t.size(12.5).weak());
                }
                if p.fields.is_empty() {
                    ui.label(RichText::new(t("arch.nothing_in_it", "Nothing in it")).size(12.0).weak());
                }
                self.show_fields(ui, o, &with_what_it_is(o, &p.fields));
            });
        }
    }

    fn show_type(&mut self, ui: &mut Ui, o: &Outline, name: &str) {
        let ty = &o.types[name];
        ui.horizontal(|ui| {
            self.way_back(ui);
            ui.add(egui::Label::new(RichText::new(visual(name)).size(15.0).strong()).truncate());
            ui.label(RichText::new(&ty.sort).weak());
        });
        self.markdown_in(ui, &ty.about);
        if !ty.kind.is_empty() {
            ui.label(RichText::new(visual(&ty.kind)).size(12.5));
        }
        let mut go = None;
        if !ty.of.is_empty() {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(if ty.sort == "union" { t("arch.one_of_these", "One of these:") } else { t("arch.made_of", "Made of:") }).size(12.5).weak());
                for n in ty.of.iter().take(60) {
                    if ui.link(visual(n)).clicked() {
                        go = Some(n.clone());
                    }
                }
            });
        }
        self.show_fields(ui, o, &ty.fields);
        for v in ty.values.iter().take(MOST_SHOWN) {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(visual(&v.name)).monospace().size(12.5));
                if let Some(n) = v.number {
                    ui.label(RichText::new(format!("= {n}")).size(12.0).weak());
                }
                if !v.about.is_empty() {
                    ui.label(RichText::new(visual(&v.about)).size(12.5).weak());
                }
            });
        }
        if !ty.kept_free.is_empty() {
            ui.label(RichText::new(fill("arch.kept_free", "Not used again: {what}", &[("what", &ty.kept_free.join(", "))])).size(12.0).weak());
        }
        // where it's used, which is what one asks next
        let uses = |l: &[Field]| -> bool {
            fn any(l: &[Field], n: &str) -> bool {
                l.iter().any(|f| f.of.iter().any(|o| o == n) || any(&f.inside, n))
            }
            any(l, name)
        };
        let used: Vec<(Part, String)> = o.groups.iter().enumerate().flat_map(|(g, x)| x.items.iter().enumerate().map(move |(i, x)| (g, i, x))).filter(|x| x.2.parts.iter().any(|p| uses(&p.fields))).map(|(g, i, x)| (Part::Item(g, i), format!("{} {}", x.verb, x.name)))
            .chain(o.types.iter().filter(|(k, t)| *k != name && (uses(&t.fields) || t.of.iter().any(|o| o == name))).map(|(k, _)| (Part::Type(k.clone()), k.clone()))).take(40).collect();
        if !used.is_empty() {
            head(ui, t("arch.used_by", "Used by"));
            for (part, label) in used {
                if ui.link(RichText::new(visual(&label)).size(12.5)).clicked() {
                    self.open_part(part);
                }
            }
        }
        if let Some(n) = go.filter(|n| o.types.contains_key(n)) {
            self.open_part(Part::Type(n));
        }
    }

    fn open_part(&mut self, p: Part) {
        let c = &mut self.architecture.contracts;
        if c.open.as_ref() != Some(&p) {
            c.trail.extend(c.open.replace(p));
            // nobody goes back further
            if c.trail.len() > 100 {
                c.trail.remove(0);
            }
        }
    }

    pub(super) fn show_fields(&mut self, ui: &mut Ui, o: &Outline, all: &[Field]) {
        fn flat<'a>(l: &'a [Field], deep: usize, out: &mut Vec<(usize, &'a Field)>) {
            for f in l {
                if out.len() > MOST_SHOWN {
                    return;
                }
                out.push((deep, f));
                flat(&f.inside, deep + 1, out);
            }
        }
        let mut rows = vec![];
        flat(all, 0, &mut rows);
        let more = rows.len() > MOST_SHOWN;
        let dark = self.prefs.dark;
        for (i, (deep, f)) in rows.into_iter().take(MOST_SHOWN).enumerate() {
            let mut go = None;
            ui.push_id(("field", i), |ui| {
                let all = ui.available_rect_before_wrap();
                let inner = all.with_min_x(all.left() + 6.0 + deep.min(8) as f32 * 16.0);
                ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
                    ui.spacing_mut().item_spacing = vec2(6.0, 1.0);
                    ui.horizontal_wrapped(|ui| {
                        let mut name = RichText::new(visual(&f.name)).monospace().size(12.5);
                        if f.old {
                            name = name.strikethrough();
                        }
                        ui.label(name.strong());
                        // its types lead to where they're told of
                        let known = f.of.iter().find(|n| o.types.contains_key(*n));
                        match known {
                            Some(n) => {
                                if ui.link(RichText::new(visual(&f.kind)).size(12.5).color(accent(dark)).underline()).clicked() {
                                    go = Some(n.clone());
                                }
                            }
                            None => drop(ui.label(RichText::new(visual(&f.kind)).size(12.5).color(accent(dark).gamma_multiply(0.85)))),
                        }
                        if f.needed {
                            ui.label(RichText::new(t("arch.needed", "needed")).size(11.5).color(super::knowledge::shade("#c65102", dark)));
                        }
                        if let Some(n) = f.number {
                            ui.label(RichText::new(format!("= {n}")).size(11.5).weak());
                        }
                        if f.old {
                            ui.label(RichText::new(t("arch.on_its_way_out", "On its way out")).size(11.5).weak());
                        }
                    });
                    let mut more = vec![];
                    if !f.about.is_empty() {
                        more.push(crate::architecture::markdown::plain(&f.about));
                    }
                    if !f.values.is_empty() {
                        let n = f.values.len().saturating_sub(12);
                        more.push(fill("arch.only_values", "One of: {values}", &[("values", &(f.values.iter().take(12).cloned().collect::<Vec<_>>().join(", ") + &if n > 0 { format!(" +{n}") } else { String::new() }))]));
                    }
                    if !f.limits.is_empty() {
                        more.push(f.limits.clone());
                    }
                    if !f.usual.is_empty() {
                        more.push(fill("arch.usual_value", "If it isn't said: {value}", &[("value", &f.usual)]));
                    }
                    for l in more {
                        wrapped(ui, &visual(&l), |t| t.size(12.0).weak());
                    }
                });
            });
            if let Some(n) = go {
                self.open_part(Part::Type(n));
            }
        }
        if more {
            ui.label(RichText::new(t("arch.more_fields", "There are more than are shown here. See the text for the others.")).size(12.0).weak());
        }
    }

    // ---------------------------------------------------------------------- as text

    /// A text with numbered lines. Only those in view are laid out.
    fn source_view(&mut self, ui: &mut Ui, text: &str) {
        let lines = &mut self.architecture.contracts.lines;
        if lines.as_ref().is_none_or(|l| l.0 != text) {
            // a line without an end would take as long as all of it
            let all = text.lines().map(|l| match l.char_indices().nth(2000) {
                Some((i, _)) => format!("{}…", &l[..i]),
                None => l.replace('\t', "    "),
            });
            *lines = Some((text.into(), all.collect()));
        }
        let lines = &lines.as_ref().expect("just made").1;
        let font = FontId::new(12.5, egui::FontFamily::Name("8".into()));
        let digits = lines.len().to_string().len() as f32 * 8.0 + 12.0;
        egui::ScrollArea::both().id_salt("source").auto_shrink(false).show_rows(ui, 17.0, lines.len(), |ui, seen| {
            for i in seen {
                let g = ui.painter().layout_no_wrap(lines[i].clone(), font.clone(), ui.visuals().text_color());
                let (r, resp) = ui.allocate_exact_size(vec2((digits + g.size().x + 20.0).max(ui.available_width()), 17.0 - ui.spacing().item_spacing.y), Sense::hover());
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &lines[i]));
                ui.painter().text(pos2(r.left() + digits - 8.0, r.top()), egui::Align2::RIGHT_TOP, (i + 1).to_string(), font.clone(), ui.visuals().weak_text_color());
                ui.painter().galley(pos2(r.left() + digits, r.top()), g, ui.visuals().text_color());
            }
        });
    }

    fn contract_text(&mut self, ui: &mut Ui, c: &Arc<Contract>) {
        ui.horizontal(|ui| {
            if !self.view {
                let small = c.text.len() <= MOST_TYPED;
                let b = ui.add_enabled(small, egui::Button::new(t("arch.contract_write", "Write or paste it…")));
                if b.on_disabled_hover_text(t("arch.too_long_to_type", "It's too long to be written in here. Change the file, and read that")).clicked() {
                    self.write_field(Kind::Contract, &c.id, "text");
                }
                if ui.button(t("arch.contract_other_file", "From a file…")).clicked() {
                    self.ask = Some(Ask::ContractAgainst);
                }
            }
            if ui.button(t("arch.copy_text", "Copy")).clicked() {
                ui.ctx().copy_text(c.text.clone());
                self.tell(t("arch.copied", "Copied"));
            }
            ui.label(RichText::new(crate::architecture::documents::size_text(c.text.len() as u64)).size(12.0).weak());
        });
        ui.add_space(2.0);
        self.source_view(ui, &c.text);
    }

    // ---------------------------------------------------------------------- what changed

    /// What it can be compared with: versions that have another text of it, and how it is now if something else is shown.
    fn contract_versions(&mut self, c: &Contract) -> Vec<(Against, String)> {
        let Some(s) = self.session() else { return vec![] };
        let key = (c.id.clone(), s.number(), s.state());
        let known = self.architecture.contracts.others.as_ref().filter(|o| o.0 == key).map(|o| o.1.clone());
        let mut out = known.unwrap_or_else(|| {
            let out = self.other_texts(c);
            self.architecture.contracts.others = Some((key, out.clone()));
            out
        });
        if let Some(a @ Against::File { name, .. }) = &self.architecture.contracts.against {
            out.push((a.clone(), name.clone()));
        }
        out
    }

    fn other_texts(&self, c: &Contract) -> Vec<(Against, String)> {
        let Some(s) = self.session() else { return vec![] };
        let other = |m: &crate::architecture::Model| m.contracts.get(&c.id).is_some_and(|x| x.text != c.text && !x.is_empty());
        let mut out = vec![];
        // a version is only held against those before it, so that what's added isn't told as removed
        let before = match s.showing() {
            Showing::Version(id) => s.project().versions.iter().position(|v| v.id == *id).unwrap_or(0),
            _ => s.project().versions.len(),
        };
        if matches!(s.showing(), Showing::Draft(_)) && other(s.current()) {
            out.push((Against::Now, t("arch.how_it_is_now", "How it is now").to_string()));
        }
        let versions = s.project().versions.iter().take(before).rev().filter(|v| other(&v.model));
        out.extend(versions.map(|v| (Against::Version(v.id.clone()), format!("{}, {}", v.name, super::history::when(v.time)))));
        out
    }

    /// The earlier text and the later one, whichever of them is the one that's shown.
    fn contract_sides(&self, c: &Arc<Contract>, a: &Against) -> Option<(Contract, Contract)> {
        let s = self.session()?;
        let own = Contract::clone(c);
        Some(match a {
            Against::Version(id) => (Contract::clone(s.version(id)?.model.contracts.get(&c.id)?), own),
            // what's now is what a proposal would change
            Against::Now => (Contract::clone(s.current().contracts.get(&c.id)?), own),
            Against::File { text, .. } => (own.clone(), Contract { text: text.clone(), ..own }),
        })
    }

    fn contract_changes(&mut self, ui: &mut Ui, c: &Arc<Contract>) {
        let all = self.contract_versions(c);
        // one that can't be chosen any more isn't
        let now = self.architecture.contracts.against.clone().filter(|a| all.iter().any(|x| x.0 == *a)).or_else(|| all.first().map(|x| x.0.clone()));
        ui.horizontal(|ui| {
            ui.label(RichText::new(t("arch.compared_with", "Compared with")).size(12.5));
            ui.scope(|ui| {
                ui.set_max_width(300.0);
                if let Some(a) = &now
                    && let Some(n) = pick(ui, "against", t("arch.compared_with", "Compared with"), a, &all)
                {
                    self.architecture.contracts.against = Some(n);
                }
            });
            if ui.button(t("arch.compare_file", "A file…")).clicked() {
                self.ask = Some(Ask::ContractAgainst);
            }
        });
        let Some(a) = now else {
            ui.add_space(20.0);
            wrapped(ui, t("arch.nothing_to_compare", "No version has another text of this contract. Compare it with a file, or keep a version before you change it."), |t| t.weak());
            return;
        };
        let Some((before, after)) = self.contract_sides(c, &a) else { return };
        let known = self.architecture.contracts.compared.as_ref().filter(|k| Arc::ptr_eq(&k.0, c) && k.1 == a).map(|k| k.2.clone());
        let r = known.unwrap_or_else(|| {
            let sides = |x: &Contract, which: &str| x.outline().map_err(|e| Trouble { why: format!("{which}: {}", e.why), ..e });
            let r = sides(&before, t("arch.earlier_text", "The earlier text")).and_then(|x| Ok(compare(after.kind, &x, &sides(&after, t("arch.later_text", "The later text"))?)));
            let r = Arc::new(r);
            self.architecture.contracts.compared = Some((c.clone(), a.clone(), r.clone()));
            r
        });
        if let Against::File { name, text } = &a {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(fill("arch.if_taken", "This is what would change if {name} took the place of what's here.", &[("name", name)])).size(12.5).weak());
                if !self.view && *text != c.text && ui.button(t("arch.take_text", "Take it over")).clicked() {
                    self.take_contract_text(c, name, text);
                }
            });
        }
        match &*r {
            Ok(x) => self.show_contract_differences(ui, x),
            Err(e) => {
                ui.colored_label(bad(ui), trouble_text(e));
            }
        }
    }

    fn take_contract_text(&mut self, c: &Contract, name: &str, text: &str) {
        self.settle();
        let mut f = json!({ "text": text, "file": name, "read": now_ms() });
        // it says itself which one it is by now
        if let Ok(o) = contracts::read(c.kind, text) && !o.version.is_empty() && c.outline().is_ok_and(|old| old.version == c.version || c.version.is_empty()) {
            f["version"] = json!(o.version.chars().take(60).collect::<String>());
        }
        if self.carry_out(&format!("Read {} again", c.name), vec![Command::Patch { kind: Kind::Contract, id: c.id.clone(), fields: fields(f) }]) {
            let x = &mut self.architecture.contracts;
            (x.against, x.tab, x.open) = (None, Tab::Contents, None);
            self.tell(t("arch.text_taken", "Taken over"));
        }
    }

    fn show_contract_differences(&mut self, ui: &mut Ui, x: &Comparison) {
        let dark = self.prefs.dark;
        ui.horizontal_wrapped(|ui| {
            for w in Weight::ALL {
                let n = x.count(w);
                ui.label(RichText::new(format!("{}: {n}", weight_word(w))).size(13.0).strong().color(if n > 0 { super::knowledge::shade(weight_color(w), dark) } else { ui.visuals().weak_text_color() }));
                ui.add_space(8.0);
            }
        });
        if x.texts > 0 {
            ui.label(RichText::new(fill("arch.texts_changed", "Descriptions that are others: {n}", &[("n", &x.texts.to_string())])).size(12.5).weak());
        }
        if x.all.is_empty() {
            ui.add_space(8.0);
            ui.label(t("arch.no_differences", "Both say the same."));
            return;
        }
        if x.cut {
            ui.label(RichText::new(t("arch.more_differences", "There are more than are listed here.")).size(12.5).weak());
        }
        ui.add_space(4.0);
        const ROW: f32 = 40.0;
        egui::ScrollArea::vertical().id_salt("differences").auto_shrink(false).show_rows(ui, ROW, x.all.len(), |ui, seen| {
            for d in &x.all[seen] {
                let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width() - 10.0, ROW), Sense::hover());
                let what = super::findings::said(&d.what);
                let at = d.at.join("  ›  ");
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, format!("{}: {at}. {what}", weight_word(d.weight))));
                let color = super::knowledge::shade(weight_color(d.weight), dark);
                ui.painter().rect_filled(Rect::from_min_size(r.min + vec2(0.0, 3.0), vec2(3.0, ROW - 6.0)), 1.5, color);
                let sign = match d.how {
                    How::Added => icons::PLUS,
                    How::Changed => icons::PENCIL,
                    How::Removed => icons::MINUS,
                };
                icons::paint(ui.painter(), Rect::from_center_size(pos2(r.left() + 16.0, r.top() + 11.0), vec2(13.0, 13.0)), sign, color, 1.5);
                let line = |top: f32| Rect::from_min_max(pos2(r.left() + 30.0, r.top() + top), pos2(r.right() - 4.0, r.top() + top + 18.0));
                cell(ui.painter(), line(2.0), &visual(&at), ui.visuals().text_color(), 13.0);
                cell(ui.painter(), line(19.0), &visual(&what), ui.visuals().weak_text_color(), 12.5);
                resp.on_hover_text(format!("{at}\n{what}"));
            }
        });
    }

    // ---------------------------------------------------------------------- about it

    fn contract_facts(&mut self, ui: &mut Ui, c: &Arc<Contract>) {
        let of = (Kind::Contract, c.id.as_str());
        if self.view {
            ui.label(RichText::new(c.kind.name()).weak());
            if !c.description.trim().is_empty() {
                let blocks = self.read_text(&c.description);
                if let Some(l) = super::docs::show_blocks(ui, &blocks) {
                    self.follow_link(&l);
                }
                ui.spacing_mut().item_spacing.y = 4.0;
            }
        } else {
            self.text_field(ui, of, "name", &c.name, t("arch.name", "Name"), 1);
            ui.columns(2, |l| {
                head(&mut l[0], t("arch.contract_kind", "Kind"));
                let kinds: Vec<(ContractKind, String)> = ContractKind::ALL.iter().map(|k| (*k, k.name().to_string())).collect();
                if let Some(k) = pick(&mut l[0], "contract kind", t("arch.contract_kind", "Kind"), &c.kind, &kinds) {
                    self.patch(&format!("Change what {} is", c.name), Kind::Contract, &c.id, json!({ "kind": k }));
                }
                self.text_field(&mut l[1], of, "version", &c.version, t("arch.version", "Version"), 1);
            });
            self.text_field(ui, of, "description", &c.description, t("arch.description", "Description"), 3);
        }
        self.linked(ui, of, "providers", Kind::Object, &c.providers, t("arch.who_offers", "Who offers it"), t("arch.add_provider", "Add who offers it"));
        self.linked(ui, of, "consumers", Kind::Object, &c.consumers, t("arch.who_uses", "Who uses it"), t("arch.add_consumer", "Add who uses it"));
        self.contract_servers(ui, c);
        if !c.url.is_empty() || !self.view {
            if self.view { head(ui, t("arch.contract_url", "Address of it")) } else { self.text_field(ui, of, "url", &c.url, t("arch.contract_url", "Address of it"), 1) }
            if !c.url.trim().is_empty() && Self::way(ui, icons::OPEN_LINK, &visual(&c.url), links::target(&c.url) != links::Target::Refused) {
                self.ask_open(&c.url);
            }
            ui.label(RichText::new(t("arch.contract_url_about", "It's only opened if you click it. Nothing is fetched from there.")).size(11.5).weak());
        }
        if !c.file.is_empty() {
            head(ui, t("arch.contract_file", "Read from"));
            ui.add(egui::Label::new(RichText::new(visual(&c.file)).size(12.5)).wrap());
            if c.read > 0 {
                ui.label(RichText::new(super::history::when(c.read)).size(11.5).weak());
            }
        }
        self.written_end(ui, Kind::Contract, &c.id, t("arch.delete_contract", "Delete contract"));
    }

    fn contract_servers(&mut self, ui: &mut Ui, c: &Arc<Contract>) {
        if c.servers.is_empty() && self.view {
            return;
        }
        head(ui, t("arch.servers", "Servers"));
        let mut left = None;
        for (i, s) in c.servers.iter().enumerate() {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                let text = if s.description.is_empty() { s.url.clone() } else { format!("{}  ·  {}", s.url, s.description) };
                ui.scope(|ui| {
                    ui.set_max_width(ui.available_width() - if self.view { 0.0 } else { 26.0 });
                    if Self::way(ui, icons::LINK, &visual(&text), links::target(&s.url) != links::Target::Refused) {
                        self.ask_open(&s.url);
                    }
                });
                if !self.view && icon_button(ui, icons::CLOSE, &fill("arch.take_away", "Remove {name}", &[("name", &s.url)]), false, true, 22.0, "").clicked() {
                    left = Some(i);
                }
            });
        }
        if !self.view && let Some(url) = super::knowledge::add_field(ui, "contract server", t("arch.add_server", "Add an address")) {
            let mut l = c.servers.clone();
            l.push(Address { url: url.trim().into(), ..Default::default() });
            self.patch(&format!("Add a server of {}", c.name), Kind::Contract, &c.id, json!({ "servers": l }));
        }
        if let Some(i) = left {
            let mut l = c.servers.clone();
            l.remove(i);
            self.patch(&format!("Remove a server of {}", c.name), Kind::Contract, &c.id, json!({ "servers": l }));
        }
    }
}
