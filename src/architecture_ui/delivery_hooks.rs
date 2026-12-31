//! Where GitHub and GitLab tell a shared landscape of releases and tags: the addresses for it, each with a secret that's shown once.

use super::beside::{Then, What};
use super::dialogs::field;
use super::following::about;
use super::inspector::{Picked, head, pick, search_pick};
use super::{App, ArchitectureDialog};
use crate::app::Dialog;
use crate::architecture::delivery::{ReleaseStatus, main_environment};
use crate::architecture::{Id, Kind, Model};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::ui::{bad, first_button, icon_button, wrapped};
use egui::{RichText, Ui, vec2};
use serde_json::{Value, json};

#[derive(Clone, Debug, Default)]
pub struct HookDialog {
    at: At,
    sent: bool,
    problem: Option<String>,
}

#[derive(Clone, Debug, Default)]
enum At {
    #[default]
    List,
    Edit(Box<Form>),
    /// What's to be put in at the other side: the kind, the address and the secret.
    Made(String, String, String),
    /// Whether one is really to go.
    Delete(Id, String),
}

#[derive(Clone, Debug, Default)]
struct Form {
    id: Option<Id>,
    name: String,
    kind: String,
    pattern: String,
    tells: String,
    status: ReleaseStatus,
    environment: Id,
    objects: Vec<Id>,
    fresh: bool,
}

fn forge(kind: &str) -> &'static str {
    if kind == "gitlab" { "GitLab" } else { "GitHub" }
}

fn text(v: &Value, k: &str) -> String {
    v[k].as_str().unwrap_or_default().into()
}

impl App {
    pub fn ask_release_hooks(&mut self) {
        self.settle();
        if let Some(b) = self.beside_mut() {
            b.want_again(What::ReleaseHooks);
        }
        self.dialog = Some(Dialog::Architecture(ArchitectureDialog::ReleaseHook(Box::default())));
    }

    /// Returns whether it stays open.
    pub(super) fn release_hook_dialog(&mut self, ui: &mut Ui, d: &mut HookDialog) -> bool {
        ui.set_width(500.0);
        let ctx = ui.ctx().clone();
        if d.sent && let Some(a) = self.came_back() {
            d.sent = false;
            match a {
                Ok(v) => {
                    d.at = match v["secret"].as_str() {
                        Some(s) => At::Made(text(&v, "kind"), text(&v, "address"), s.into()),
                        None => At::List,
                    };
                    if let Some(b) = self.beside_mut() {
                        b.want_again(What::ReleaseHooks);
                    }
                }
                Err(e) => d.problem = Some(e),
            }
        }
        let Some(m) = self.session().map(|s| s.current().clone()) else { return false };
        let mut keep = true;
        let mut next = None;
        match &mut d.at {
            At::List => {
                ui.heading(t("arch.h_title", "Releases from GitHub and GitLab"));
                about(ui, t("arch.h_about", "They send what's released or tagged to an address of this server, signed with a secret. Nothing is fetched from there."));
                ui.add_space(4.0);
                let l = self.there().and_then(|b| b.hooks.clone());
                if l.is_none() {
                    ui.label(RichText::new(t("arch.asking", "Asking the server…")).weak());
                }
                egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                    for h in l.iter().flatten() {
                        ui.push_id(&h["id"], |ui| self.hook_row(ui, &m, h, &mut next));
                        ui.separator();
                    }
                });
                if l.is_some_and(|l| l.is_empty()) {
                    ui.label(RichText::new(t("arch.h_none", "There's none yet.")).weak());
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if first_button(ui, t("arch.h_new", "New address…"), vec2(120.0, 28.0)).clicked() {
                        let environment = main_environment(&m).unwrap_or_default();
                        next = Some(At::Edit(Box::new(Form { kind: "github".into(), pattern: "v*".into(), tells: "releases".into(), status: ReleaseStatus::Live, environment, fresh: true, ..Default::default() })));
                    }
                    keep = !ui.button(t("buttons.close", "Close")).clicked();
                });
            }
            At::Edit(f) => {
                ui.heading(if f.id.is_some() { t("arch.h_edit_title", "Change this address") } else { t("arch.h_new_title", "New address for releases") });
                let mut fresh = f.fresh;
                field(ui, t("arch.name", "Name"), &mut f.name, Some(&mut fresh));
                f.fresh = fresh;
                ui.columns(2, |c| {
                    let ui = &mut c[0];
                    head(ui, t("arch.h_from", "Who sends it"));
                    // what's there already sends in one way
                    ui.add_enabled_ui(f.id.is_none(), |ui| {
                        if let Some(k) = pick(ui, "hook kind", t("arch.h_from", "Who sends it"), &f.kind, &[("github".into(), "GitHub".into()), ("gitlab".into(), "GitLab".into())]) {
                            f.kind = k;
                        }
                    });
                    let ui = &mut c[1];
                    head(ui, t("arch.h_tells", "What counts"));
                    let all = [("releases".to_string(), t("arch.h_releases", "Releases").to_string()), ("tags".into(), t("arch.h_tags", "Tags").into()), ("both".into(), t("arch.h_both", "Releases and tags").into())];
                    if let Some(k) = pick(ui, "hook tells", t("arch.h_tells", "What counts"), &f.tells, &all) {
                        f.tells = k;
                    }
                });
                field(ui, t("arch.h_pattern", "Only tags like this. A * stands for anything"), &mut f.pattern, None);
                ui.columns(2, |c| {
                    let ui = &mut c[0];
                    head(ui, t("arch.h_environment", "It's for the environment"));
                    let all: Vec<(Id, String)> = m.environments_in_order().iter().map(|e| (e.id.clone(), e.name.clone())).collect();
                    if let Some(e) = pick(ui, "hook environment", t("arch.h_environment", "It's for the environment"), &f.environment, &all) {
                        f.environment = e;
                    }
                    let ui = &mut c[1];
                    head(ui, t("arch.h_status", "And is noted as"));
                    let all: Vec<(ReleaseStatus, String)> = [ReleaseStatus::Live, ReleaseStatus::UnderWay, ReleaseStatus::Planned].iter().map(|s| (*s, super::delivery::release_word(*s).into())).collect();
                    if let Some(s) = pick(ui, "hook status", t("arch.h_status", "And is noted as"), &f.status, &all) {
                        f.status = s;
                    }
                });
                head(ui, t("arch.r_what", "What it brings"));
                let mut gone = None;
                for (i, o) in f.objects.iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(visual(&m.path_of(o))).size(13.0));
                        let name = m.name_of(Kind::Object, o);
                        if icon_button(ui, icons::CLOSE, &fill("arch.r_not_this", "It doesn't bring {name}", &[("name", &name)]), false, true, 20.0, "").clicked() {
                            gone = Some(i);
                        }
                    });
                }
                if let Some(i) = gone {
                    f.objects.remove(i);
                }
                let all = m.objects.values().filter(|o| o.kind.runs() && !f.objects.contains(&o.id)).map(|o| (o.id.clone(), m.path_of(&o.id))).collect();
                let label = t("arch.r_add_object", "Add a system, an app or a store");
                if let Some(Picked::One(o)) = search_pick(ui, "hook object", label, None, label, all, false) {
                    f.objects.push(o);
                }
                trouble(ui, d.problem.as_deref());
                ui.add_space(8.0);
                let fits = !f.name.trim().is_empty() && !f.objects.is_empty() && !d.sent;
                ui.horizontal(|ui| {
                    if ui.add_enabled_ui(fits, |ui| first_button(ui, t("buttons.save", "Save"), vec2(90.0, 28.0)).clicked()).inner {
                        (d.sent, d.problem) = (true, None);
                        let mut v = json!({ "name": f.name.trim(), "pattern": f.pattern.trim(), "tells": f.tells, "status": f.status, "environment": f.environment, "objects": f.objects });
                        match &f.id {
                            Some(id) => self.do_beside(&ctx, "PATCH", &format!("/release-hooks/{id}"), v, Then::Dialog),
                            None => {
                                v["kind"] = json!(f.kind);
                                self.do_beside(&ctx, "POST", "/release-hooks", v, Then::Dialog);
                            }
                        }
                    }
                    if ui.button(t("buttons.cancel", "Cancel")).clicked() {
                        next = Some(At::List);
                    }
                });
            }
            At::Made(kind, address, secret) => {
                ui.heading(fill("arch.h_made", "Now at {forge}", &[("forge", forge(kind))]));
                let how = if kind == "gitlab" {
                    t("arch.h_gitlab", "In the project, under Settings and Webhooks, add one with this address and this secret token. Choose “Releases events” or “Tag push events”.")
                } else {
                    t("arch.h_github", "In the repository, under Settings and Webhooks, add one with this address and this secret. The content type is application/json. Choose single events: “Releases”, or “Pushes” for tags.")
                };
                wrapped(ui, how, |t| t);
                for (label, v) in [(t("arch.h_address", "Address"), &*address), (t("arch.h_secret", "Secret"), &*secret)] {
                    head(ui, label);
                    ui.horizontal(|ui| {
                        let mut shown = v.as_str();
                        ui.add(egui::TextEdit::singleline(&mut shown).desired_width(410.0).font(egui::TextStyle::Monospace).margin(egui::Margin::symmetric(8, 5)));
                        if icon_button(ui, icons::COPY, &fill("arch.h_copy", "Copy: {what}", &[("what", label)]), false, true, 26.0, "").clicked() {
                            ctx.copy_text(v.clone());
                        }
                    });
                }
                about(ui, t("arch.h_once", "The secret isn't shown again. If it's lost, delete this one and make another."));
                ui.add_space(6.0);
                if first_button(ui, t("arch.h_done", "I've put it in"), vec2(120.0, 28.0)).clicked() {
                    next = Some(At::List);
                }
            }
            At::Delete(id, name) => {
                ui.heading(visual(&fill("arch.h_delete_title", "Delete “{name}”?", &[("name", name)])));
                wrapped(ui, t("arch.h_delete_about", "What's sent there from then on is turned away. The releases stay."), |t| t);
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.add_enabled(!d.sent, egui::Button::new(RichText::new(t("buttons.delete", "Delete")).color(bad(ui)))).clicked() {
                        self.do_beside(&ctx, "DELETE", &format!("/release-hooks/{id}"), Value::Null, Then::Again(What::ReleaseHooks));
                        next = Some(At::List);
                    }
                    if ui.button(t("buttons.cancel", "Cancel")).clicked() {
                        next = Some(At::List);
                    }
                });
            }
        }
        if let Some(n) = next {
            (d.at, d.problem) = (n, None);
        }
        keep
    }

    fn hook_row(&mut self, ui: &mut Ui, m: &Model, h: &Value, next: &mut Option<At>) {
        let (id, name) = (text(h, "id"), text(h, "name"));
        ui.horizontal(|ui| {
            let mut on = h["active"] == true;
            let label = fill("arch.h_active", "{name} is on", &[("name", &name)]);
            let r = ui.checkbox(&mut on, "");
            r.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, on, &label));
            if r.changed() {
                self.do_beside(&ui.ctx().clone(), "PATCH", &format!("/release-hooks/{id}"), json!({ "active": on }), Then::Again(What::ReleaseHooks));
            }
            ui.label(RichText::new(visual(&name)).strong());
            ui.label(RichText::new(format!("{}  ·  {}", forge(h["kind"].as_str().unwrap_or_default()), visual(h["pattern"].as_str().unwrap_or_default()))).size(12.5).weak());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if icon_button(ui, icons::DELETE, &fill("arch.h_delete", "Delete {name}", &[("name", &name)]), false, true, 24.0, "").clicked() {
                    *next = Some(At::Delete(id.clone(), name.clone()));
                }
                if icon_button(ui, icons::PENCIL, &fill("arch.h_edit", "Change {name}", &[("name", &name)]), false, true, 24.0, "").clicked() {
                    *next = Some(At::Edit(Box::new(Form {
                        id: Some(id.clone()), name: name.clone(), kind: text(h, "kind"), pattern: text(h, "pattern"), tells: text(h, "tells"), status: serde_json::from_value(h["status"].clone()).unwrap_or_default(), environment: text(h, "environment"),
                        objects: serde_json::from_value(h["objects"].clone()).unwrap_or_default(), fresh: true,
                    })));
                }
            });
        });
        let objects: Vec<Id> = serde_json::from_value(h["objects"].clone()).unwrap_or_default();
        let what = objects.iter().map(|o| m.name_of(Kind::Object, o)).collect::<Vec<_>>().join(", ");
        let place = m.environments.get(h["environment"].as_str().unwrap_or_default()).map(|e| e.name.clone()).unwrap_or_default();
        ui.label(RichText::new(visual(&fill("arch.h_brings", "{what} to {place}", &[("what", &what), ("place", &place)]))).size(12.5));
        match (h["trouble"].as_str(), h["worked"].as_i64()) {
            (Some(p), _) => {
                let red = bad(ui);
                wrapped(ui, &visual(&fill("arch.h_trouble", "The last one couldn't be noted: {why}", &[("why", p)])), |t| t.size(12.0).color(red));
            }
            (_, Some(at)) => drop(ui.label(RichText::new(fill("arch.h_worked", "The last one came {when}", &[("when", &super::history::when(at))])).size(12.0).weak())),
            _ => drop(ui.label(RichText::new(t("arch.h_never", "Nothing came yet")).size(12.0).weak())),
        }
    }
}

pub(super) fn trouble(ui: &mut Ui, p: Option<&str>) {
    if let Some(p) = p {
        let red = bad(ui);
        wrapped(ui, &visual(p), |t| t.size(12.5).color(red));
    }
}
