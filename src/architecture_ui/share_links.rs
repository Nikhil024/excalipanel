//! Links that show a shared landscape, or a part of it, in any browser: making them, and closing them again. What one shows is the
//! server's to say, and `docs/architecture/links.md` has it.

use super::dialogs::field;
use super::inspector::{head, pick};
use super::sharing::{SharingDialog, What};
use super::{App, ArchitectureDialog};
use crate::app::Dialog;
use crate::architecture::overlay::{About, Facet};
use crate::architecture::view::Part;
use crate::architecture::{DraftStatus, Id, Scope, Showing};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::model::now_ms;
use crate::shared::Trouble;
use crate::ui::{bad, danger_item, first_button, icon_button, item, wrapped};
use egui::{Context, RichText, Sense, Ui, pos2, vec2};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::sync::mpsc::Receiver;

const DAY: i64 = 24 * 60 * 60 * 1000;
const CHAIN: &str = "M8 12 L12 8 M9 6 L11 4 C13.5 1.5 18.5 6.5 16 9 L14 11 M6 9 L4 11 C1.5 13.5 6.5 18.5 9 16 L11 14";

/// How things are now, or something that stays as it is.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", tag = "kind", content = "id")]
pub enum Source {
    #[default]
    Live,
    Version(Id),
    Draft(Id),
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Known {
    pub id: Id,
    pub name: String,
    pub what_name: Option<String>,
    #[serde(default)]
    pub written: bool,
    #[serde(default)]
    pub files: bool,
    pub source: Source,
    pub source_name: Option<String>,
    pub password: bool,
    pub hosts: Vec<String>,
    pub ends: Option<i64>,
    pub created: i64,
    pub made_by: Option<String>,
    pub state: String,
}

/// A new one that somebody is about to make.
#[derive(Clone, Debug, Default)]
struct Form {
    name: String,
    what: Option<Scope>,
    inside: bool,
    /// Without what's written next to the objects.
    bare: bool,
    /// With the files of documents.
    files: bool,
    source: Source,
    password: String,
    days: Option<i64>,
    hosts: String,
    /// Whether it opens with all of what it shows, and not where whoever makes it looks now.
    from_start: bool,
}

enum Doing {
    List,
    Made,
    Other,
}

#[derive(Default)]
pub struct Links {
    all: Vec<Known>,
    form: Option<Form>,
    /// The address and the code for a page. It's told once, so it stays until somebody closes it.
    made: Option<(String, String)>,
    asked: Option<(Receiver<Result<Value, Trouble>>, Doing)>,
    problem: Option<String>,
}

impl Links {
    pub fn list(&self) -> &[Known] {
        &self.all
    }

    pub fn address(&self) -> Option<&str> {
        self.made.as_ref().map(|m| m.0.as_str())
    }
}

impl App {
    pub fn ask_links(&mut self, ctx: &Context) {
        self.settle();
        if !self.may("share") {
            return self.tell(t("arch.no_links", "You can't make links to this landscape. An admin can turn that on"));
        }
        self.architecture.links = Links::default();
        self.dialog = Some(Dialog::Architecture(ArchitectureDialog::Sharing(SharingDialog { what: What::Links, ..Default::default() })));
        self.ask_about_links(ctx, Doing::List, "GET", "", None);
    }

    fn ask_about_links(&mut self, ctx: &Context, doing: Doing, method: &'static str, path: &str, body: Option<Value>) {
        let Some(x) = self.shared() else { return };
        let (a, path) = (x.account.clone(), format!("/landscapes/{}/links{path}", x.landscape));
        self.architecture.links.problem = None;
        self.architecture.links.asked = Some((crate::shared::asking(ctx, move || async move { a.ask(method, &path, body.as_ref()).await }), doing));
    }

    fn hear_of_links(&mut self, ctx: &Context) {
        let Some(r) = self.architecture.links.asked.as_ref().and_then(|a| a.0.try_recv().ok()) else { return };
        let (_, doing) = self.architecture.links.asked.take().expect("just seen");
        let l = &mut self.architecture.links;
        match (r, doing) {
            (Ok(v), Doing::List) => {
                l.all = serde_json::from_value(v["links"].clone()).unwrap_or_default();
                if v["on"] == false {
                    l.problem = Some(t("arch.links_off", "Links are turned off for this organization. An admin can turn them on in its settings").into());
                }
            }
            (Ok(v), doing) => {
                if let (Doing::Made, Some(a), Some(e)) = (doing, v["address"].as_str(), v["embed"].as_str()) {
                    (l.made, l.form) = (Some((a.into(), e.into())), None);
                }
                self.ask_about_links(ctx, Doing::List, "GET", "", None);
            }
            (Err(e), _) => l.problem = Some(e.to_string()),
        }
    }

    /// What a link can be about, with what's in front first.
    fn linkable(&self) -> Vec<(Scope, String)> {
        let Some(s) = self.session() else { return vec![] };
        let m = s.model();
        let mut all = vec![];
        if let Some(d) = self.diagram() {
            all.push((Scope::Diagram(d.id.clone()), fill("arch.link_diagram", "The diagram {name}", &[("name", &d.name)])));
            all.extend(m.flows.values().filter(|f| f.diagram == d.id).map(|f| (Scope::Flow(f.id.clone()), fill("arch.link_flow", "The flow {name}", &[("name", &f.name)]))));
        }
        if let Some(o) = self.selected_object() {
            all.push((Scope::Object(o.id.clone()), fill("arch.link_object", "{name} and what's in it", &[("name", &o.name)])));
        }
        all.push((Scope::Landscape, t("arch.link_landscape", "All of the landscape").into()));
        if m.domains.len() > 1 {
            all.extend(m.domains.values().map(|d| (Scope::Domain(d.id.clone()), fill("arch.link_domain", "The domain {name}", &[("name", &d.name)]))));
        }
        all
    }

    /// Where somebody is now, for a link that opens there: the diagram, what's in the middle and how large, what's selected, the flow that's
    /// told, and what's filtered. Nothing if there's no diagram in front, or the link is about something else.
    fn view_now(&self, what: &Scope) -> Option<Value> {
        let (s, d) = (self.session()?, self.diagram().filter(|_| self.page().is_none())?);
        let m = s.model();
        let shown = match what {
            Scope::Landscape => true,
            Scope::Domain(x) => m.objects.get(&d.scope).is_some_and(|o| o.domain == *x),
            Scope::Object(o) => m.is_within(&d.scope, o),
            Scope::Diagram(x) => *x == d.id,
            Scope::Flow(f) => m.flows.get(f).is_some_and(|f| f.diagram == d.id),
        };
        if !shown {
            return None;
        }
        let (c, zoom) = (self.canvas.view_center(), self.canvas.view().1);
        let mut v = json!({ "diagram": d.id, "camera": [c[0], c[1], zoom] });
        match self.selected_part() {
            Some(Part::Node { object, .. }) => v["select"] = json!(object),
            Some(Part::Edge { connection, .. }) => v["select"] = json!(connection),
            _ => {}
        }
        if let Some(p) = self.architecture.flows.playing.as_ref()
            && !matches!(what, Scope::Flow(f) if f != p.player.flow())
        {
            (v["flow"], v["step"]) = (json!(p.player.flow()), json!(p.player.at()));
        }
        // a link can't be filtered by everything that the app can
        let facets = |l: &std::collections::BTreeSet<Facet>| -> Vec<Value> {
            let about = |a| match a {
                About::Tag => Some("tag"),
                About::Technology => Some("technology"),
                About::Team => Some("team"),
                About::Status => Some("status"),
                About::Type | About::Relation => None,
            };
            l.iter().filter_map(|f| Some(json!({ "about": about(f.about)?, "value": f.value }))).collect()
        };
        let o = &self.architecture.filters.overlay;
        for (k, l) in [("focus", facets(&o.focus)), ("hide", facets(&o.hide))].into_iter().filter(|x| !x.1.is_empty()) {
            v[k] = json!(l);
        }
        Some(v)
    }

    /// Makes a link. If it doesn't show all of what's in the view, it's made without that, and opens as a whole.
    fn make_link(&mut self, ctx: &Context, mut v: Value, view: Option<Value>) {
        let Some(x) = self.shared() else { return };
        let (a, path) = (x.account.clone(), format!("/landscapes/{}/links", x.landscape));
        self.architecture.links.problem = None;
        self.architecture.links.asked = Some((crate::shared::asking(ctx, move || async move {
            if let Some(w) = view {
                v["view"] = w;
                match a.ask("POST", &path, Some(&v)).await {
                    Err(Trouble::No(400, ..)) => v["view"] = Value::Null,
                    r => return r,
                }
            }
            a.ask("POST", &path, Some(&v)).await
        }), Doing::Made));
    }

    /// Returns whether it stays open.
    pub(super) fn links_window(&mut self, ui: &mut Ui) -> bool {
        let ctx = ui.ctx().clone();
        self.hear_of_links(&ctx);
        ui.heading(t("arch.links_title", "Links to this landscape"));
        wrapped(ui, t("arch.links_about", "Whoever has the address of a link sees what it shows, in any browser and without an account. Comments, people and history are never in it."), |t| t.weak());
        let busy = self.architecture.links.asked.is_some();
        if let Some((address, embed)) = self.architecture.links.made.clone() {
            ui.add_space(4.0);
            ui.label(RichText::new(t("arch.link_made", "Here's its address. It's only shown now, so copy it")).strong());
            let mut shown = address.clone();
            ui.add(egui::TextEdit::singleline(&mut shown).desired_width(f32::INFINITY));
            ui.horizontal(|ui| {
                if first_button(ui, t("arch.copy_link", "Copy the address"), vec2(130.0, 28.0)).clicked() {
                    ctx.copy_text(address);
                }
                if ui.button(t("arch.copy_embed", "Copy the code for a page")).clicked() {
                    ctx.copy_text(embed);
                }
                if ui.button(t("arch.done", "Done")).clicked() {
                    self.architecture.links.made = None;
                }
            });
            ui.add_space(4.0);
        }
        if let Some(p) = &self.architecture.links.problem {
            ui.colored_label(bad(ui), visual(p));
        }
        if self.architecture.links.form.is_some() {
            self.new_link(ui, busy);
        } else {
            self.link_list(ui, busy);
        }
        ui.add_space(8.0);
        !ui.button(t("buttons.close", "Close")).clicked()
    }

    fn new_link(&mut self, ui: &mut Ui, busy: bool) {
        let ctx = ui.ctx().clone();
        let Some(mut f) = self.architecture.links.form.clone() else { return };
        let all = self.linkable();
        let what = f.what.clone().or(all.first().map(|a| a.0.clone())).unwrap_or(Scope::Landscape);
        head(ui, t("arch.link_what", "What it shows"));
        if let Some(w) = pick(ui, "link to", t("arch.link_what", "What it shows"), &what, &all) {
            f.what = Some(w);
        }
        if matches!(what, Scope::Diagram(_) | Scope::Flow(_)) {
            ui.checkbox(&mut f.inside, t("arch.link_inside", "Also what's inside of the things on it"));
        }
        let (has, files) = self.session().map(|s| &s.project().model).map_or((false, false), |m| {
            (!(m.contracts.is_empty() && m.channels.is_empty() && m.documents.is_empty()), m.documents.values().any(|d| !d.attachments.is_empty()))
        });
        if has {
            let mut with = !f.bare;
            if ui.checkbox(&mut with, t("arch.link_written", "Also the documents, contracts and channels that are about it")).changed() {
                f.bare = !with;
            }
            if with && files {
                ui.checkbox(&mut f.files, t("arch.link_files", "Also the files attached to these documents"));
            }
        }
        let mut sources = vec![(Source::Live, t("arch.link_live", "How it is now, and each change to it").to_string())];
        if let Some(p) = self.session().map(|s| s.project()) {
            sources.extend(p.versions.iter().rev().map(|v| (Source::Version(v.id.clone()), fill("arch.link_version", "The version {name}, which stays as it is", &[("name", &v.name)]))));
            sources.extend(p.drafts.iter().filter(|d| d.status == DraftStatus::InProgress).map(|d| (Source::Draft(d.id.clone()), fill("arch.link_draft", "The proposal {name}", &[("name", &d.name)]))));
        }
        if let Some(s) = pick(ui, "link shows", t("arch.link_when", "Which state it shows"), &f.source, &sources) {
            f.source = s;
        }
        field(ui, t("arch.link_password", "Password, if it needs one"), &mut f.password, None);
        head(ui, t("arch.link_ends", "Works until"));
        let ends: Vec<(Option<i64>, String)> = [None, Some(7), Some(30), Some(90), Some(365)].into_iter().map(|d| (d, match d {
            None => t("arch.link_forever", "Somebody revokes it").to_string(),
            Some(d) => fill("arch.link_days", "{n} days from now", &[("n", &d.to_string())]),
        })).collect();
        if let Some(d) = pick(ui, "link ends", t("arch.link_ends", "Works until"), &f.days, &ends) {
            f.days = d;
        }
        let view = self.view_now(&what);
        if view.is_some() {
            let mut here = !f.from_start;
            let label = t("arch.link_here", "Opens where I am now");
            if ui.checkbox(&mut here, label).on_hover_text(t("arch.link_here_about", "With the same diagram, place, selection, filters and step of a flow. Whoever opens it can go on from there")).changed() {
                f.from_start = !here;
            }
        }
        field(ui, t("arch.link_hosts", "Pages that can have it in a frame, such as https://wiki.example.com"), &mut f.hosts, None);
        field(ui, t("arch.link_name", "Name in this list, which nobody else sees"), &mut f.name, None);
        ui.add_space(6.0);
        let mut keep = true;
        ui.horizontal(|ui| {
            if ui.add_enabled_ui(!busy, |ui| first_button(ui, t("arch.make_link", "Make the link"), vec2(110.0, 28.0)).clicked()).inner {
                let hosts: Vec<&str> = f.hosts.split([',', ' ']).filter(|h| !h.is_empty()).collect();
                let mut v = json!({
                    "name": f.name, "what": what, "inside": f.inside, "source": f.source, "password": Some(&f.password).filter(|p| !p.is_empty()),
                    "hosts": hosts, "ends": f.days.map(|d| now_ms() + d * DAY),
                });
                // a server that doesn't know these yet would refuse them
                if has && !f.bare {
                    v["written"] = json!(true);
                    if f.files {
                        v["files"] = json!(true);
                    }
                }
                self.make_link(&ctx, v, view.filter(|_| !f.from_start));
            }
            keep = !ui.button(t("arch.back", "Back")).clicked();
        });
        // it's gone once the link is made
        if self.architecture.links.made.is_none() {
            self.architecture.links.form = keep.then_some(f);
        }
    }

    fn link_list(&mut self, ui: &mut Ui, busy: bool) {
        let ctx = ui.ctx().clone();
        let all = self.architecture.links.all.clone();
        ui.horizontal(|ui| {
            if first_button(ui, t("arch.new_link", "New link…"), vec2(100.0, 28.0)).clicked() {
                // what's looked at is what's likely meant
                let source = match self.session().map(|s| s.showing().clone()) {
                    Some(Showing::Version(v)) => Source::Version(v),
                    Some(Showing::Draft(d)) => Source::Draft(d),
                    _ => Source::Live,
                };
                (self.architecture.links.form, self.architecture.links.made) = (Some(Form { source, ..Default::default() }), None);
            }
            if busy {
                ui.spinner();
            }
        });
        if all.is_empty() && !busy {
            ui.label(RichText::new(t("arch.no_links_yet", "There are none yet")).weak());
        }
        let mut ask: Option<(Doing, &'static str, String)> = None;
        egui::ScrollArea::vertical().max_height(280.0).show(ui, |ui| {
            for l in &all {
                let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 42.0), Sense::hover());
                let v = ui.visuals().clone();
                icons::paint(ui.painter(), super::objects::square(r.left() + 14.0, r, 17.0), CHAIN, v.text_color(), 1.3);
                let line = |a: f32, b: f32| egui::Rect::from_min_max(pos2(r.left() + 32.0, r.top() + a), pos2(r.right() - 34.0, r.top() + b));
                super::table::cell(ui.painter(), line(2.0, 21.0), &visual(&l.name), v.text_color(), 13.5);
                let mut about = vec![match (&l.what_name, l.state.as_str()) {
                    (_, "ended") => t("arch.link_ended", "Its time is over").to_string(),
                    (_, "off") => t("arch.link_off", "Links are turned off").into(),
                    (None, _) | (_, "gone") => t("arch.link_gone", "What it was for is gone").into(),
                    (Some(w), _) => w.clone(),
                }];
                about.extend(l.source_name.clone());
                about.extend(l.written.then(|| t("arch.link_with", "with documents, contracts and channels").to_string()));
                about.extend(l.files.then(|| t("arch.link_with_files", "with files").to_string()));
                if l.password {
                    about.push(t("arch.with_password", "with a password").into());
                }
                if let Some(e) = l.ends.filter(|_| l.state != "ended") {
                    about.push(fill("arch.until", "until {when}", &[("when", &super::history::when(e))]));
                }
                about.extend(l.made_by.as_ref().map(|b| fill("arch.link_by", "by {who}", &[("who", b)])));
                let ink = if l.state == "works" { v.weak_text_color() } else { bad(ui) };
                super::table::cell(ui.painter(), line(20.0, 39.0), &visual(&about.join("  ·  ")), ink, 12.0);
                let at = egui::Rect::from_center_size(pos2(r.right() - 16.0, r.center().y), vec2(26.0, 26.0));
                ui.scope_builder(egui::UiBuilder::new().max_rect(at).id_salt(&l.id), |ui| {
                    let b = icon_button(ui, icons::MORE, &fill("arch.about_link", "More about the link {name}", &[("name", &l.name)]), false, !busy, 26.0, "");
                    egui::Popup::menu(&b).show(|ui| {
                        ui.set_width(200.0);
                        if item(ui, t("arch.rotate_link", "Give it a new address"), "") {
                            ask = Some((Doing::Made, "POST", format!("/{}/rotate", l.id)));
                        }
                        if danger_item(ui, t("arch.revoke_link", "Revoke it")) {
                            ask = Some((Doing::Other, "DELETE", format!("/{}", l.id)));
                        }
                    });
                });
            }
        });
        if let Some((doing, method, path)) = ask {
            self.ask_about_links(&ctx, doing, method, &path, Some(json!({})));
        }
    }
}
