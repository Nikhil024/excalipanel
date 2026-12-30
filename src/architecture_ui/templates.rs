//! Examples to start a project from. They're ordinary project files that come with the app, and each one that's opened is a
//! project of its own, with ids that no other has.

use super::{App, ArchitectureDialog, first_diagram};
use crate::app::Dialog;
use crate::architecture::{Project, Session, amounts, view};
use crate::lang::{fill, t, visual};
use crate::model::{new_id, now_ms};
use crate::raster;
use crate::ui::{accent, icon_button, wrapped};
use crate::icons;
use egui::{Color32, FontId, Rect, RichText, Sense, Ui, pos2, vec2};
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};
use std::time::Instant;

/// An example that comes with the app. Its name and what it's about are in its file.
pub struct Template {
    /// The name of its file.
    pub key: &'static str,
    text: &'static str,
    /// The diagram that tells best what it's about, for its picture.
    pub face: &'static str,
}

macro_rules! templates {
    ($($key:literal $file:literal $face:literal,)*) => {
        &[$(Template { key: $key, text: include_str!(concat!("../../assets/architecture/", $file)), face: $face },)*]
    };
}

/// The one with a past first, and then the simple ones.
pub static TEMPLATES: &[Template] = templates! {
    "explore" "templates/explore.excalipanel" "ExploreStoreWarehouse",
    "checkout" "checkout.excalipanel" "inside",
    "news-reader" "templates/news-reader.excalipanel" "d-fetcher",
    "architecture-tool" "templates/architecture-tool.excalipanel" "d-inside",
    "commerce" "templates/commerce.excalipanel" "d-context",
    "marketplace" "templates/marketplace.excalipanel" "d-context",
    "bank" "templates/bank.excalipanel" "d-watch",
    "low-code" "templates/low-code.excalipanel" "d-inside",
    "microservices" "templates/microservices.excalipanel" "d-services",
    "event-driven" "templates/event-driven.excalipanel" "d-events",
    "deployment" "templates/deployment.excalipanel" "d-regions",
    "networking" "templates/networking.excalipanel" "d-networks",
};

impl Template {
    /// As it's in its file, with the ids it has there.
    pub fn project(&self) -> Project {
        Project::parse(self.text).expect("it's tested")
    }

    /// A project to work with.
    pub fn instantiate(&self) -> Project {
        let p = self.project();
        if !p.versions.is_empty() || !p.drafts.is_empty() {
            return p.of_today(&mut new_id, now_ms());
        }
        let name = p.model.landscape.name.clone();
        p.duplicate(&name, &mut new_id, now_ms())
    }
}

/// All of them as they're shown, read once.
fn known() -> &'static [(&'static Template, Arc<Project>)] {
    static KNOWN: OnceLock<Vec<(&'static Template, Arc<Project>)>> = OnceLock::new();
    KNOWN.get_or_init(|| TEMPLATES.iter().map(|t| (t, Arc::new(t.project()))).collect())
}

/// The page to choose one from.
#[derive(Default)]
pub struct Templates {
    /// By their names, for how they look now: whether that's dark, and the pixels per point.
    pictures: HashMap<&'static str, egui::TextureHandle>,
    look: (bool, f32),
}

/// How wide a card is, without the room between them.
const CARD: egui::Vec2 = vec2(262.0, 262.0);
const PICTURE: egui::Vec2 = vec2(250.0, 146.0);

impl App {
    /// Shows the examples there are.
    pub fn ask_template(&mut self) {
        self.settle();
        self.dialog = Some(Dialog::Architecture(ArchitectureDialog::Templates(Templates::default())));
    }

    /// Opens one as a new project, to be changed at will.
    pub fn open_template(&mut self, key: &str) {
        let Some(t) = TEMPLATES.iter().find(|t| t.key == key) else { return };
        self.settle();
        self.show_project(Session::new(t.instantiate()));
    }

    /// Returns whether it stays open.
    pub(super) fn templates_dialog(&mut self, ui: &mut Ui, of: &mut Templates) -> bool {
        let screen = ui.ctx().content_rect().size();
        ui.set_width((screen.x - 90.0).min(3.0 * CARD.x + 2.0 * 12.0 + 14.0));
        ui.set_height((screen.y - 90.0).min(680.0));
        let mut keep = true;
        ui.horizontal(|ui| {
            ui.heading(t("arch.templates", "Start with an example"));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if icon_button(ui, icons::CLOSE, t("buttons.close", "Close"), false, true, 26.0, "").clicked() {
                    keep = false;
                }
            });
        });
        let en = "Each one opens as a new project of your own. Change whatever you like, or go back to the examples for another one.";
        wrapped(ui, crate::lang::plain("arch.templates_about", en), |t| t.weak());
        ui.add_space(6.0);
        let look = (self.prefs.dark, ui.ctx().pixels_per_point());
        if of.look != look {
            (of.look, of.pictures) = (look, HashMap::new());
        }
        let started = Instant::now();
        let mut wanted = None;
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(12.0, 12.0);
            let columns = (((ui.available_width() + 12.0 - 8.0) / (CARD.x + 12.0)) as usize).max(1);
            for row in known().chunks(columns) {
                ui.horizontal(|ui| {
                    for (t, p) in row {
                        if card(ui, t, p, of, &started) {
                            wanted = Some(t.key);
                        }
                    }
                });
            }
        });
        if let Some(key) = wanted {
            self.open_template(key);
            keep = false;
        }
        keep
    }
}

fn card(ui: &mut Ui, t: &Template, p: &Project, of: &mut Templates, started: &Instant) -> bool {
    let (r, resp) = ui.allocate_exact_size(CARD, Sense::click());
    let l = &p.model.landscape;
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &l.name));
    if resp.gained_focus() {
        resp.scroll_to_me(None);
    }
    if !ui.is_rect_visible(r) {
        return resp.clicked();
    }
    let v = ui.visuals().clone();
    let line = if resp.hovered() || resp.has_focus() { egui::Stroke::new(1.5, accent(v.dark_mode)) } else { v.window_stroke };
    ui.painter().rect(r, 8.0, v.extreme_bg_color, line, egui::StrokeKind::Inside);
    let at = Rect::from_min_size(r.min + vec2(6.0, 6.0), PICTURE);
    let paper = crate::color::resolve("#ffffff", v.dark_mode);
    ui.painter().rect_filled(at, 5.0, Color32::from_rgb(paper.0, paper.1, paper.2));
    match of.pictures.get(t.key) {
        Some(p) => {
            let size = p.resolution_vec2() / ui.ctx().pixels_per_point();
            ui.painter().image(p.id(), Rect::from_center_size(at.center(), size), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        }
        // they come one after the other, so that the page is there at once
        None if started.elapsed().as_millis() > 10 => ui.ctx().request_repaint(),
        None => {
            if let Some(image) = picture(t, p, of.look) {
                of.pictures.insert(t.key, ui.ctx().load_texture("template", image, egui::TextureOptions::LINEAR));
            }
            ui.ctx().request_repaint();
        }
    }
    let text = |s: &str, size: f32, color: Color32, y: f32, rows: usize| {
        let mut job = egui::text::LayoutJob::simple(visual(s), FontId::proportional(size), color, CARD.x - 22.0);
        job.wrap.max_rows = rows;
        let g = ui.painter().layout_job(job);
        ui.painter().galley(pos2(r.left() + 11.0, r.top() + y), g, color);
    };
    let weak = v.weak_text_color();
    text(&l.name, 15.0, v.text_color(), 158.0, 1);
    text(&l.description, 12.0, weak, 180.0, 3);
    let [objects, _, diagrams] = amounts(&p.model, None).map(|n| n.to_string());
    let flows = p.model.flows.len().to_string();
    let en = "Objects: {objects} · Diagrams: {diagrams} · Flows: {flows}";
    text(&fill("arch.template_amounts", en, &[("objects", &objects), ("diagrams", &diagrams), ("flows", &flows)]), 11.0, weak, 238.0, 1);
    resp.on_hover_ui(|ui| {
        ui.set_max_width(320.0);
        ui.label(RichText::new(visual(&l.description)));
        let first = first_diagram(&p.model);
        let mut names: Vec<_> = p.model.diagrams.values().map(|d| (Some(&d.id) != first.as_ref(), d.level, d.order, &d.name)).collect();
        names.sort_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)).then(a.2.total_cmp(&b.2)));
        for n in names {
            ui.label(RichText::new(format!("·  {}", visual(n.3))).size(12.0).weak());
        }
    })
    .clicked()
}

fn picture(t: &Template, p: &Project, (dark, pixels): (bool, f32)) -> Option<egui::ColorImage> {
    let scene = view::project(&p.model, p.model.diagrams.get(t.face)?, &p.files);
    let images = raster::Images::default();
    let cx = raster::Context { dark, canvas: scene.background(), files: &scene.files, images: &images };
    let b = raster::drawn_bounds(&scene.elements, &cx);
    let fits = ((PICTURE.x as f64 - 8.0) / b.width().max(1.0)).min((PICTURE.y as f64 - 8.0) / b.height().max(1.0)).min(0.6);
    let pm = raster::render_scene(&scene.elements, b, fits * pixels as f64, None, &cx)?;
    Some(egui::ColorImage::from_rgba_premultiplied([pm.width() as usize, pm.height() as usize], pm.data()))
}
