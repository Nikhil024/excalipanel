//! A flow as C4's dynamic diagram or as a sequence diagram, to look at. It's made of the flow each time, so there's nothing to change
//! on it, and it's never out of date.

use super::{App, Format, Page};
use crate::architecture::dynamic::{Told, told};
use crate::architecture::{Id, Scope, flow_text, mermaid_dynamic};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::raster;
use crate::ui::icon_button;
use egui::{Color32, Rect, RichText, Sense, TextureHandle, Ui, Vec2, pos2, vec2};

/// Lanes with arrows between them.
pub(super) const SEQUENCE: &str = "M4 3 L4 17 M16 3 L16 17 M4 7 L16 7 M13 4.8 L16 7 L13 9.2 M16 13 L4 13 M7 10.8 L4 13 L7 15.2";
/// Boxes with numbered lines.
pub(super) const DYNAMIC: &str = "M2.5 3 L8.5 3 L8.5 8 L2.5 8 Z M11.5 12 L17.5 12 L17.5 17 L11.5 17 Z M8.5 5.5 L14.5 5.5 L14.5 12 M12.5 9.8 L14.5 12 L16.5 9.8 M4.5 12 L6 11 L6 16.5";

/// What a picture was made for: the project with its state, the flow and how it's told, whether it's dark, and how large.
type Look = (u64, u64, Id, Told, bool, i32);

#[derive(Default)]
pub struct Telling {
    pub flow: Option<Id>,
    pub how: Told,
    zoom: f32,
    offset: Vec2,
    fit: bool,
    made: Option<(Look, Option<TextureHandle>, Vec2)>,
}

/// More pixels than this at once are more than some graphics cards take.
const MOST: f64 = 8000.0;

impl App {
    /// Shows a flow in one of these ways, in place of its diagram.
    pub fn show_told(&mut self, flow: &str, how: Told) {
        if how == Told::OnDiagram {
            return self.show_flow(flow, None);
        }
        self.stop_flow(false);
        let x = &mut self.architecture.telling;
        (x.flow, x.how, x.fit) = (Some(flow.into()), how, true);
        self.turn_to(Page::Told);
    }

    pub(super) fn told_page(&mut self, ui: &mut Ui) {
        let x = &self.architecture.telling;
        let how = x.how;
        let flow = x.flow.clone().and_then(|f| self.session()?.model().flows.get(&f).cloned());
        let Some(f) = flow else {
            ui.label(RichText::new(t("arch.flow_is_gone", "This flow isn't there any more.")).weak());
            return;
        };
        let mut next = how;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.set_min_height(28.0);
            ui.add(egui::Label::new(RichText::new(visual(&f.name)).size(15.0).strong()).truncate());
            ui.separator();
            for (v, icon, label) in [
                (Told::OnDiagram, icons::DIAGRAM, t("arch.told_on_diagram", "On its diagram")),
                (Told::Dynamic, DYNAMIC, t("arch.told_dynamic", "Dynamic diagram")),
                (Told::Sequence, SEQUENCE, t("arch.told_sequence", "Sequence diagram")),
            ] {
                let on = v == how;
                if super::canvas::word_button_on(ui, icon, label, on).clicked() && !on {
                    next = v;
                }
            }
            ui.separator();
            if icon_button(ui, icons::MINUS, t("buttons.zoomOut", "Zoom out"), false, true, 28.0, "").clicked() {
                self.zoom_told(1.0 / 1.25);
            }
            if icon_button(ui, icons::PLUS, t("buttons.zoomIn", "Zoom in"), false, true, 28.0, "").clicked() {
                self.zoom_told(1.25);
            }
            if icon_button(ui, icons::FRAME, t("arch.see_all", "See all of it"), false, true, 28.0, "").clicked() {
                self.architecture.telling.fit = true;
            }
            ui.separator();
            if ui.button(t("arch.copy_mermaid", "Copy as Mermaid")).clicked()
                && let Some(s) = self.session()
            {
                let text = if how == Told::Dynamic { mermaid_dynamic(s.model(), &f) } else { flow_text::mermaid(s.model(), &f) };
                ui.ctx().copy_text(text);
                self.tell(t("arch.copied", "Copied"));
            }
            if ui.button(t("arch.export_menu", "Export…")).clicked() {
                self.ask_give(Some(Scope::Flow(f.id.clone())), Some(Format::Png));
                self.give_told(how);
            }
        });
        ui.add_space(6.0);
        let area = ui.available_rect_before_wrap();
        self.told_picture(ui, &f.id, how, area);
        if next != how {
            self.show_told(&f.id, next);
        }
    }

    fn zoom_told(&mut self, by: f32) {
        let x = &mut self.architecture.telling;
        x.zoom = (x.zoom * by).clamp(0.1, 4.0);
    }

    fn told_picture(&mut self, ui: &mut Ui, flow: &str, how: Told, area: Rect) {
        let resp = ui.interact(area, ui.scope_id().with("told picture"), Sense::click_and_drag());
        let (dark, key) = (self.prefs.dark, self.arch.as_ref().map_or(0, |v| v.project));
        let Some((state, text)) = self.session().map(|s| {
            let f = s.model().flows.get(flow);
            (s.state(), f.map(|f| flow_text::outline(s.model(), f)).unwrap_or_default())
        }) else {
            return;
        };
        // what's in the picture can be read by those who don't see it
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, &text));
        let paper = crate::color::resolve("#ffffff", dark);
        ui.painter().rect(area, 8.0, Color32::from_rgb(paper.0, paper.1, paper.2), ui.visuals().window_stroke, egui::StrokeKind::Inside);
        let points = ui.ctx().pixels_per_point();
        let x = &mut self.architecture.telling;
        if x.zoom <= 0.0 {
            x.zoom = 1.0;
        }
        if resp.dragged() {
            x.offset += resp.drag_delta();
        }
        if resp.hovered() {
            let (scroll, zoom, at) = ui.input(|i| (i.smooth_scroll_delta(), i.zoom_delta(), i.pointer.hover_pos()));
            x.offset += scroll;
            if let Some(p) = at.filter(|_| zoom != 1.0) {
                let new = (x.zoom * zoom).clamp(0.1, 4.0);
                let q = p - area.min;
                x.offset = q - (q - x.offset) * (new / x.zoom);
                x.zoom = new;
            }
        }
        // it's drawn at the size it's seen at, in steps, so that it stays sharp
        let step = |z: f32| (z.max(0.05).log2() * 2.0).ceil() as i32;
        let (fit, zoom) = (x.fit, x.zoom);
        let look = (key, state, flow.to_string(), how, dark, step(zoom));
        let fresh = x.made.as_ref().is_some_and(|m| m.0 == look);
        if !fresh || fit {
            let Some(s) = self.session() else { return };
            let Some(scene) = s.model().flows.get(flow).and_then(|f| told(s.model(), f, how, &s.project().files)) else { return };
            let images = raster::Images::default();
            let cx = raster::Context { dark, canvas: scene.background(), files: &scene.files, images: &images };
            let b = raster::drawn_bounds(&scene.elements, &cx).expand(24.0);
            let size = vec2(b.width() as f32, b.height() as f32);
            if fit {
                let k = ((area.width() - 16.0) / size.x).min((area.height() - 16.0) / size.y).clamp(0.1, 1.0);
                let x = &mut self.architecture.telling;
                (x.fit, x.zoom) = (false, k);
                x.offset = (area.size() - size * k) / 2.0;
            }
            let zoom = self.architecture.telling.zoom;
            let scale = (2f64.powf(f64::from(step(zoom)) / 2.0) * f64::from(points)).min(MOST / b.width().max(b.height()).max(1.0));
            let pm = (!b.is_empty()).then(|| raster::render_scene(&scene.elements, b, scale, None, &cx)).flatten();
            let texture = pm.map(|pm| {
                let image = egui::ColorImage::from_rgba_premultiplied([pm.width() as usize, pm.height() as usize], pm.data());
                ui.ctx().load_texture("told", image, egui::TextureOptions::LINEAR)
            });
            let look = (key, state, flow.to_string(), how, dark, step(zoom));
            self.architecture.telling.made = Some((look, texture, size));
        }
        let x = &self.architecture.telling;
        if let Some((_, Some(p), size)) = &x.made {
            let r = Rect::from_min_size(area.min + x.offset, *size * x.zoom);
            ui.painter_at(area.shrink(1.0)).image(p.id(), r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        }
    }

    /// The ways to show a flow, for its menu.
    pub(super) fn told_entries(&mut self, ui: &mut Ui, flow: &str) {
        if crate::ui::item(ui, t("arch.show_dynamic", "Show as a dynamic diagram"), "") {
            self.show_told(flow, Told::Dynamic);
        }
        if crate::ui::item(ui, t("arch.show_sequence", "Show as a sequence diagram"), "") {
            self.show_told(flow, Told::Sequence);
        }
    }
}

/// What it's called, for lists.
pub(super) fn told_word(h: Told) -> &'static str {
    match h {
        Told::OnDiagram => t("arch.told_on_diagram", "On its diagram"),
        Told::Dynamic => t("arch.told_dynamic", "Dynamic diagram"),
        Told::Sequence => t("arch.told_sequence", "Sequence diagram"),
    }
}

/// "Checkout, as a sequence diagram", for the name of a file.
pub(super) fn told_name(name: &str, h: Told) -> String {
    match h {
        Told::OnDiagram => name.into(),
        h => fill("arch.told_name", "{name}, {how}", &[("name", name), ("how", &told_word(h).to_lowercase())]),
    }
}
