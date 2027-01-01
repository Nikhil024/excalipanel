//! Filling in a technology from its own web page. The button says which host is asked. What came is shown, and only what's ticked is taken over. A picture
//! can be at another host, and then that one is asked by a button of its own.

use super::beside::Then;
use super::following::about;
use super::{App, ArchitectureDialog};
use crate::app::Dialog;
use crate::architecture::technologies::{self, picture};
use crate::architecture::webpage::{self, MOST_BYTES, Said, host};
use crate::architecture::{Id, Kind, Technology};
use crate::lang::{fill, t, visual};
use crate::model::{FileData, Files};
use crate::shared::ask;
use crate::ui::{first_button, wrapped};
use egui::{RichText, Ui, vec2};
use serde_json::{Value, json};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError};

/// What a page said, and what of it is to be taken over.
pub struct WebPageDialog {
    technology: Id,
    url: String,
    asking: Option<Receiver<Result<Said, String>>>,
    fetching: Option<Receiver<Result<FileData, String>>>,
    /// What the server is asked for, as there can be an answer for somebody else.
    sent: Option<bool>,
    said: Option<Said>,
    image: Option<(Arc<FileData>, Option<egui::TextureHandle>)>,
    title: bool,
    description: bool,
    picture: bool,
    pub problem: Option<String>,
}

/// Gets a page from this computer. Only computers on the internet are asked.
fn page(url: &str) -> Result<Said, String> {
    ask::said(url, &|u| ask::page(u, None, "text/html,application/xhtml+xml", MOST_BYTES, true))
}

fn image(url: &str) -> Result<FileData, String> {
    let p = ask::page(url, None, "image/*", technologies::MOST_BYTES, true)?;
    match p.status {
        _ if p.cut => Err(t("arch.picture_heavy", "That picture has more than 4 MB").into()),
        200..=299 => picture(&p.body).map_err(|_| t("arch.w_no_picture", "That isn't a picture that can be read").into()),
        s => Err(fill("ask.status", "It answered with {status}", &[("status", &s.to_string())])),
    }
}

impl App {
    /// The button at a technology with an address. A browser can only have a server ask.
    pub(super) fn web_page_button(&mut self, ui: &mut Ui, tech: &Technology) {
        let Some(h) = host(&tech.url) else { return };
        if cfg!(target_arch = "wasm32") && self.shared().is_none() || self.shared().is_some() && self.there().is_none() {
            return;
        }
        let b = ui.button(visual(&fill("arch.w_ask", "Fill in from {host}…", &[("host", &h)])));
        if b.on_hover_text(t("arch.w_ask_about", "Asks that host for the page, and shows what it says about itself before anything is taken over")).clicked() {
            self.ask_web_page(ui.ctx(), &tech.id.clone());
        }
    }

    pub fn ask_web_page(&mut self, ctx: &egui::Context, technology: &str) {
        self.settle();
        let Some(tech) = self.session().and_then(|s| s.model().technologies.get(technology).cloned()) else { return };
        let url = tech.url.trim().to_string();
        let mut d = WebPageDialog { technology: technology.into(), url: url.clone(), asking: None, fetching: None, sent: None, said: None, image: None, title: false, description: false, picture: false, problem: None };
        if self.shared().is_some() {
            d.sent = Some(false);
            self.do_beside(ctx, "POST", "/web-page", json!({ "url": url }), Then::Dialog);
        } else {
            d.asking = Some(crate::ai::aside(ctx, move || page(&url)));
        }
        self.dialog = Some(Dialog::Architecture(ArchitectureDialog::WebPage(Box::new(d))));
    }

    fn ask_page_picture(&mut self, ctx: &egui::Context, d: &mut WebPageDialog) {
        let Some(url) = d.said.as_ref().map(|s| s.picture.clone()) else { return };
        d.problem = None;
        if self.shared().is_some() {
            d.sent = Some(true);
            self.do_beside(ctx, "POST", "/web-page", json!({ "url": url, "picture": true }), Then::Dialog);
        } else {
            d.fetching = Some(crate::ai::aside(ctx, move || image(&url)));
        }
    }

    fn page_came(&mut self, ctx: &egui::Context, d: &mut WebPageDialog, s: Said) {
        let Some(tech) = self.session().and_then(|s| s.model().technologies.get(&d.technology).cloned()) else { return };
        // what somebody wrote isn't to be lost by a click too fast
        (d.title, d.description, d.picture) = (false, !s.description.is_empty() && tech.description.trim().is_empty(), !tech.custom);
        let same = webpage::is_same_place(&s.picture, &d.url);
        d.said = Some(s);
        if same {
            self.ask_page_picture(ctx, d);
        }
    }

    /// Returns whether it stays open.
    pub(super) fn web_page_dialog(&mut self, ui: &mut Ui, d: &mut WebPageDialog) -> bool {
        ui.set_width(460.0);
        let ctx = ui.ctx().clone();
        let Some(tech) = self.session().and_then(|s| s.model().technologies.get(&d.technology).cloned()) else { return false };
        if let Some(r) = &d.asking {
            match r.try_recv() {
                Ok(x) => {
                    d.asking = None;
                    match x {
                        Ok(s) => self.page_came(&ctx, d, s),
                        Err(e) => d.problem = Some(e),
                    }
                }
                Err(TryRecvError::Empty) => {}
                Err(_) => d.asking = None,
            }
        }
        if let Some(r) = &d.fetching {
            match r.try_recv() {
                Ok(x) => {
                    d.fetching = None;
                    match x {
                        Ok(f) => d.image = Some((Arc::new(f), None)),
                        Err(e) => d.problem = Some(e),
                    }
                }
                Err(TryRecvError::Empty) => {}
                Err(_) => d.fetching = None,
            }
        }
        if let Some(of_picture) = d.sent && let Some(a) = self.came_back() {
            d.sent = None;
            match a {
                Ok(v) if of_picture => {
                    use base64::Engine;
                    // it's looked at again, as the server could be anybody's
                    let f = v["picture"].as_str().and_then(|s| base64::engine::general_purpose::STANDARD.decode(s).ok()).and_then(|b| picture(&b).ok());
                    match f {
                        Some(f) => d.image = Some((Arc::new(f), None)),
                        None => d.problem = Some(t("arch.w_no_picture", "That isn't a picture that can be read").into()),
                    }
                }
                Ok(v) => {
                    let s: Said = serde_json::from_value(v).unwrap_or_default();
                    self.page_came(&ctx, d, s);
                }
                Err(e) => d.problem = Some(e),
            }
        }
        let busy = d.asking.is_some() || d.fetching.is_some() || d.sent.is_some();
        ui.heading(visual(&fill("arch.w_title", "What {host} says", &[("host", &host(&d.url).unwrap_or_default())])));
        about(ui, &fill("arch.w_about", "Nothing is taken over for {name} that isn't ticked.", &[("name", &tech.name)]));
        ui.add_space(4.0);
        let mut ask = false;
        match &mut d.said {
            None if d.problem.is_none() => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(RichText::new(t("arch.w_asking", "Asking…")).weak());
                });
            }
            None => {}
            Some(s) => {
                let line = |ui: &mut Ui, on: &mut bool, name: &str, text: &str, old: &str| {
                    let there = !text.is_empty() && text != old;
                    ui.add_enabled_ui(there, |ui| ui.checkbox(on, RichText::new(name).strong()));
                    *on &= there;
                    ui.indent(name, |ui| {
                        match text {
                            "" => drop(ui.label(RichText::new(t("arch.w_nothing", "It says nothing about that")).size(12.5).weak())),
                            _ if !there => drop(ui.label(RichText::new(t("arch.w_same", "It's the same already")).size(12.5).weak())),
                            _ => wrapped(ui, &visual(text), |t| t.size(13.0)),
                        }
                        if there && !old.trim().is_empty() {
                            wrapped(ui, &visual(&fill("arch.w_in_place_of", "in place of: {old}", &[("old", old)])), |t| t.size(12.0).weak());
                        }
                    });
                };
                line(ui, &mut d.title, t("arch.name", "Name"), &s.title, &tech.name);
                line(ui, &mut d.description, t("arch.description", "Description"), &s.description, &tech.description);
                if s.picture.is_empty() {
                    d.picture = false;
                } else {
                    ui.add_enabled_ui(d.image.is_some(), |ui| ui.checkbox(&mut d.picture, RichText::new(t("arch.w_picture", "Picture")).strong()));
                    ui.indent("picture", |ui| match &mut d.image {
                        Some((f, shown)) => {
                            let tex = shown.get_or_insert_with(|| {
                                let size = [64usize, 64];
                                let image = f.bytes().and_then(|b| image::load_from_memory(&b).ok()).map(|i| i.resize(64, 64, image::imageops::FilterType::Triangle).to_rgba8());
                                let image = image.map_or_else(|| egui::ColorImage::filled(size, egui::Color32::TRANSPARENT), |i| egui::ColorImage::from_rgba_unmultiplied([i.width() as usize, i.height() as usize], &i));
                                ctx.load_texture("from a page", image, Default::default())
                            });
                            ui.add(egui::Image::new(&*tex).fit_to_exact_size(vec2(44.0, 44.0)).alt_text(t("arch.w_picture", "Picture")));
                        }
                        None if busy => drop(ui.spinner()),
                        None => {
                            let h = host(&s.picture).unwrap_or_default();
                            wrapped(ui, &visual(&fill("arch.w_picture_at", "It's at {host}.", &[("host", &h)])), |t| t.size(12.5).weak());
                            ask = ui.button(visual(&fill("arch.w_ask_picture", "Ask {host} for it", &[("host", &h)]))).clicked();
                        }
                    });
                }
            }
        }
        if ask {
            self.ask_page_picture(&ctx, d);
        }
        super::delivery_hooks::trouble(ui, d.problem.as_deref());
        ui.add_space(8.0);
        let mut keep = true;
        let takes = d.title || d.description || d.picture && d.image.is_some();
        ui.horizontal(|ui| {
            if ui.add_enabled_ui(takes, |ui| first_button(ui, t("arch.w_take", "Take it over"), vec2(120.0, 28.0)).clicked()).inner {
                keep = false;
                let mut v = serde_json::Map::<String, Value>::new();
                let s = d.said.clone().unwrap_or_default();
                if d.title {
                    v.insert("name".into(), json!(s.title));
                }
                if d.description {
                    v.insert("description".into(), json!(s.description));
                }
                if let Some((f, _)) = d.image.as_ref().filter(|_| d.picture) {
                    if let Some(s) = self.session_mut() {
                        s.add_files(&Files::from([(f.id.clone(), f.clone())]));
                    }
                    v.extend([("custom".to_string(), json!(true)), ("icon".into(), json!(f.id))]);
                }
                self.patch(&format!("Fill in {} from its page", tech.name), Kind::Technology, &tech.id, Value::Object(v));
            }
            if ui.button(t("buttons.cancel", "Cancel")).clicked() {
                keep = false;
            }
        });
        keep
    }
}
