//! Memories as a map: each object is a circle, and what's remembered about it is around it. Names that lead nowhere yet are circles too, as somebody
//! meant something by them. Lines only come with the one that's chosen, as all of them at once say nothing.

use super::knowledge::shade;
use super::memory::{Known, LOOK, kind_color, kind_icon_of, memory_word};
use super::objects::nothing_here;
use crate::app::App;
use crate::architecture::memory::{self, Circle, Leads, MemoryMap, Memory, MemoryKind, Wanted};
use crate::architecture::{Graph, Id, Model};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::ui::accent;
use egui::{Align2, Color32, FontId, Pos2, Rect, RichText, Sense, Stroke, Ui, Vec2, pos2, vec2};
use std::collections::HashMap;
use std::sync::Arc;

/// How large the circle of an object is, and what's remembered about it.
const MIDDLE: f32 = 22.0;
const DOT: f32 = 9.0;
/// More than so many around one nobody tells apart. The rest is said as a number.
const MOST_DOTS: usize = 60;

/// Where the dots around a circle are, in rings, and how far the last one goes.
fn around(n: usize) -> (Vec<Vec2>, f32) {
    let mut out = vec![];
    let (mut r, step) = (MIDDLE + DOT + 7.0, 2.0 * DOT + 5.0);
    while out.len() < n {
        let room = ((std::f32::consts::TAU * r) / step).floor().max(1.0) as usize;
        let here = room.min(n - out.len());
        for i in 0..here {
            // the first one is at the top, and a ring that isn't full is still even
            let a = std::f32::consts::TAU * i as f32 / here as f32 - std::f32::consts::FRAC_PI_2;
            out.push(vec2(a.cos(), a.sin()) * r);
        }
        r += step;
    }
    (out, if n == 0 { MIDDLE } else { r - step + DOT })
}

struct Placed {
    at: Pos2,
    far: f32,
    dots: Vec<Vec2>,
}

/// Puts the circles into rows that fit the width, in the order they have. Gives where each is and how high all of it is.
fn rows(sizes: &[usize], width: f32) -> (Vec<Placed>, f32) {
    let all: Vec<(Vec<Vec2>, f32)> = sizes.iter().map(|n| around((*n).min(MOST_DOTS))).collect();
    let wide = |far: f32| (far * 2.0 + 24.0).max(124.0);
    let (mut out, mut top, mut i): (Vec<Placed>, f32, usize) = (vec![], 10.0, 0);
    while i < all.len() {
        let (mut end, mut w) = (i, 0.0);
        while end < all.len() && (end == i || w + wide(all[end].1) <= width) {
            w += wide(all[end].1);
            end += 1;
        }
        let high = all[i..end].iter().map(|a| a.1).fold(0.0f32, f32::max);
        // what's left over goes between them
        let more = ((width - w) / (end - i) as f32).clamp(0.0, 40.0);
        let mut left = 0.0;
        for (dots, far) in &all[i..end] {
            let w = wide(*far) + more;
            out.push(Placed { at: pos2(left + w / 2.0, top + high), far: *far, dots: dots.clone() });
            left += w;
        }
        top += high * 2.0 + 52.0;
        i = end;
    }
    (out, top)
}

fn dot(p: &egui::Painter, c: Pos2, k: MemoryKind, ink: Color32, ground: Color32, strong: bool) {
    // each kind has a shape of its own, so that nobody has to tell colours apart
    let r = if strong { DOT + 2.0 } else { DOT };
    let stroke = Stroke::new(1.6, ink);
    let fill = if strong { ink } else { ink.gamma_multiply(0.25) };
    p.circle_filled(c, r + 1.0, ground);
    let shape = match k {
        MemoryKind::Note => egui::epaint::CircleShape { center: c, radius: r - 1.0, fill, stroke }.into(),
        MemoryKind::Convention => egui::epaint::RectShape::new(Rect::from_center_size(c, Vec2::splat(r * 1.7)), 2.0, fill, stroke, egui::StrokeKind::Inside).into(),
        MemoryKind::Pitfall => egui::Shape::convex_polygon(vec![c + vec2(0.0, -r), c + vec2(r, r * 0.8), c + vec2(-r, r * 0.8)], fill, stroke),
    };
    p.add(shape);
}

impl App {
    fn mapped(&mut self, m: &Model, of: &(Arc<Vec<Memory>>, Arc<Graph>), known: &Known, rows: &[usize]) -> Arc<MemoryMap> {
        let w: Wanted = self.architecture.memory.wanted.clone();
        if let Some((k, x, l)) = &self.architecture.memory.mapped
            && Arc::ptr_eq(&k.0, &of.0) && Arc::ptr_eq(&k.1, &of.1) && *x == w
        {
            return l.clone();
        }
        let l = Arc::new(memory::map(m, &of.0, rows, &known.names));
        self.architecture.memory.mapped = Some((of.clone(), w, l.clone()));
        l
    }

    pub(super) fn memory_map(&mut self, ui: &mut Ui, m: &Model, of: &(Arc<Vec<Memory>>, Arc<Graph>), listed: &[usize]) {
        if listed.is_empty() {
            if nothing_here(ui, false, ("", "")) {
                self.architecture.memory.wanted = Wanted::default();
            }
            return;
        }
        let known = self.known_memories(of);
        let map = self.mapped(m, of, &known, listed);
        self.memory_signs(ui, &map);
        let all = ui.available_rect_before_wrap();
        let side = if self.architecture.memory.chosen.is_some() { (all.width() * 0.36).clamp(260.0, 420.0) } else { 0.0 };
        let left = Rect::from_min_max(all.min, pos2(all.right() - side - if side > 0.0 { 20.0 } else { 0.0 }, all.bottom()));
        ui.scope_builder(egui::UiBuilder::new().max_rect(left).id_salt("map"), |ui| self.draw_memory_map(ui, m, &of.0, &known, &map));
        if side > 0.0 {
            let right = Rect::from_min_max(pos2(all.right() - side, all.top()), all.max);
            ui.painter().vline(right.left() - 10.0, right.y_range(), ui.visuals().widgets.noninteractive.bg_stroke);
            ui.scope_builder(egui::UiBuilder::new().max_rect(right).id_salt("chosen"), |ui| self.about_memory(ui, m, of));
        }
    }

    /// What the signs on the map mean.
    fn memory_signs(&self, ui: &mut Ui, map: &MemoryMap) {
        let dark = self.prefs.dark;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 5.0;
            let ground = ui.visuals().panel_fill;
            for k in MemoryKind::ALL {
                let (r, _) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::hover());
                dot(ui.painter(), r.center(), k, shade(kind_color(k), dark), ground, false);
                ui.label(RichText::new(memory_word(k)).size(12.0));
                ui.add_space(8.0);
            }
            let (r, _) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::hover());
            ui.painter().circle_stroke(r.center(), DOT + 1.0, Stroke::new(2.0, shade(LOOK, dark)));
            ui.label(RichText::new(t("arch.mem_sign_look", "To be looked at again")).size(12.0));
            if !map.nowhere.is_empty() {
                ui.add_space(8.0);
                let (r, _) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::hover());
                dashed(ui.painter(), r.center(), 9.0, ui.visuals().weak_text_color());
                ui.label(RichText::new(t("arch.mem_sign_nowhere", "Named, and not there yet")).size(12.0));
            }
            if map.more > 0 {
                ui.add_space(8.0);
                ui.label(RichText::new(fill("arch.mem_map_more", "{n} more aren't on the map. Filter to see them", &[("n", &map.more.to_string())])).size(12.0).weak());
            }
        });
        ui.add_space(2.0);
    }

    fn draw_memory_map(&mut self, ui: &mut Ui, m: &Model, all: &[Memory], known: &Known, map: &MemoryMap) {
        let dark = self.prefs.dark;
        let chosen = self.architecture.memory.chosen.clone();
        let jump = std::mem::take(&mut self.architecture.jump_to_chosen);
        let mut now: Option<Id> = None;
        let mut only: Option<Id> = None;
        egui::ScrollArea::vertical().id_salt("memory map").auto_shrink(false).show(ui, |ui| {
            let width = ui.available_width() - 12.0;
            let sizes: Vec<usize> = map.circles.iter().map(|c| c.memories.len()).chain(map.nowhere.iter().map(|_| 0)).collect();
            let (places, high) = rows(&sizes, width);
            let (area, _) = ui.allocate_exact_size(vec2(width, high), Sense::hover());
            let by = area.min.to_vec2();
            let v = ui.visuals().clone();
            let p = ui.painter().clone();
            let objects: HashMap<&Id, usize> = map.circles.iter().enumerate().filter_map(|(i, c)| Some((c.object.as_ref()?, i))).collect();
            let of_dots: HashMap<(usize, usize), Pos2> = map.circles.iter().enumerate().flat_map(|(i, c)| {
                let x = &places[i];
                c.memories.iter().zip(&x.dots).map(move |(r, d)| ((i, *r), x.at + *d + by))
            }).collect();
            // the lines are below everything
            if let Some(at) = chosen.as_ref().and_then(|c| all.iter().position(|r| r.id == *c)) {
                let names = memory::names_in(&all[at].text);
                let mine: Vec<(usize, Pos2)> = of_dots.iter().filter(|(k, _)| k.1 == at).map(|(k, p)| (k.0, *p)).collect();
                if let Some((home, from)) = mine.iter().min_by_key(|x| x.0).copied() {
                    let ink = accent(v.dark_mode);
                    let to = |q: Pos2, near: f32, broken: bool| {
                        let way = q - from;
                        let end = q - way.normalized() * near.min(way.length());
                        let line = if broken { egui::Shape::dashed_line(&[from, end], Stroke::new(1.5, ink), 5.0, 4.0) } else { vec![egui::Shape::line_segment([from, end], Stroke::new(1.5, ink))] };
                        p.extend(line);
                    };
                    mine.iter().filter(|x| x.0 != home).for_each(|x| to(x.1, DOT, false));
                    for n in &names {
                        match Self::leads(known, n) {
                            Leads::To(_, id) => if let Some(i) = objects.get(&id).filter(|i| !mine.iter().any(|x| x.0 == **i)) { to(places[*i].at + by, MIDDLE, false) },
                            Leads::Memory(id) => if let Some((_, q)) = of_dots.iter().find(|(k, _)| all[k.1].id == id) { to(*q, DOT, false) },
                            Leads::Nowhere => if let Some(i) = map.nowhere.iter().position(|g| crate::architecture::plain_name(&g.0) == crate::architecture::plain_name(n)) { to(places[map.circles.len() + i].at + by, MIDDLE, true) },
                        }
                    }
                }
            }
            for (i, c) in map.circles.iter().enumerate() {
                let x = &places[i];
                let at = x.at + by;
                if !ui.is_rect_visible(Rect::from_center_size(at, Vec2::splat(x.far * 2.0 + 60.0))) && !jump {
                    continue;
                }
                self.memory_circle(ui, m, c, at, &mut only);
                for (r, d) in c.memories.iter().zip(&x.dots) {
                    let (r, q, look) = (&all[*r], at + *d, known.look[*r].is_needed());
                    let resp = ui.interact(Rect::from_center_size(q, Vec2::splat(2.0 * DOT + 3.0)), ui.scope_id().with(("dot", i, &r.id)), Sense::click());
                    let on = chosen.as_ref() == Some(&r.id);
                    let label = format!("{}: {}{}", memory_word(r.kind), r.title, if look { format!(", {}", t("arch.mem_look", "look at it")) } else { String::new() });
                    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, &label));
                    dot(&p, q, r.kind, shade(kind_color(r.kind), dark), v.panel_fill, on || resp.hovered());
                    if look {
                        p.circle_stroke(q, DOT + 2.5, Stroke::new(2.0, shade(LOOK, dark)));
                    }
                    if resp.has_focus() {
                        p.circle_stroke(q, DOT + 5.0, Stroke::new(1.5, accent(v.dark_mode)));
                    }
                    if on && jump {
                        resp.scroll_to_me(Some(egui::Align::Center));
                    }
                    let resp = resp.on_hover_text(visual(&r.title));
                    if resp.clicked() {
                        now = Some(r.id.clone());
                    }
                }
                let more = c.memories.len().saturating_sub(MOST_DOTS);
                let name = if more > 0 { format!("{} (+{more})", c.name) } else { c.name.clone() };
                // right below what's there, as most have nothing at the bottom
                let low = x.dots.iter().filter(|d| d.x.abs() < 55.0).map(|d| d.y + DOT + 3.0).fold(MIDDLE, f32::max);
                name_below(ui, pos2(at.x, at.y + low + 5.0), &name, x.far * 2.0 + 20.0, false);
            }
            for (i, (name, from)) in map.nowhere.iter().enumerate() {
                let at = places[map.circles.len() + i].at + by;
                let resp = ui.interact(Rect::from_center_size(at, Vec2::splat(2.0 * MIDDLE)), ui.scope_id().with(("nowhere", i)), Sense::click());
                let about = fill("arch.mem_nowhere", "{name} isn't there yet. {n} name it", &[("name", name), ("n", &from.len().to_string())]);
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &about));
                dashed(&p, at, MIDDLE - 3.0, if resp.hovered() || resp.has_focus() { v.text_color() } else { v.weak_text_color() });
                p.text(at, Align2::CENTER_CENTER, "?", FontId::proportional(15.0), v.weak_text_color());
                name_below(ui, pos2(at.x, at.y + MIDDLE + 5.0), name, 110.0, true);
                let resp = resp.on_hover_text(visual(&about));
                if resp.clicked() {
                    // the next one that names it, to go through all of them
                    let next = chosen.as_ref().and_then(|c| from.iter().position(|r| all[*r].id == *c)).map_or(0, |n| (n + 1) % from.len());
                    now = from.get(next).map(|r| all[*r].id.clone());
                }
            }
        });
        if let Some(id) = now {
            // once more on the same lets go of it
            self.architecture.memory.chosen = (chosen.as_ref() != Some(&id)).then_some(id);
        }
        if let Some(o) = only {
            self.architecture.memory.wanted.object = if self.architecture.memory.wanted.object.as_ref() == Some(&o) { None } else { Some(o) };
        }
    }

    fn memory_circle(&self, ui: &Ui, m: &Model, c: &Circle, at: Pos2, only: &mut Option<Id>) {
        let v = ui.visuals();
        let n = c.memories.len().to_string();
        let label = match &c.object {
            Some(_) => fill("arch.mem_circle", "{name}, {n} memories", &[("name", &c.name), ("n", &n)]),
            None => fill("arch.mem_circle_all", "All of the landscape, {n} memories", &[("n", &n)]),
        };
        let resp = ui.interact(Rect::from_center_size(at, Vec2::splat(2.0 * MIDDLE)), ui.scope_id().with(("circle", &c.object)), Sense::click());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &label));
        let o = c.object.as_ref().and_then(|o| m.objects.get(o));
        let gone = c.object.is_some() && o.is_none();
        let on = resp.hovered() || resp.has_focus();
        let fill_ = if c.object.is_none() { accent(v.dark_mode).gamma_multiply(0.18) } else { v.extreme_bg_color };
        ui.painter().circle(at, MIDDLE, fill_, Stroke::new(if on { 2.2 } else { 1.4 }, if on { accent(v.dark_mode) } else { v.widgets.inactive.fg_stroke.color.gamma_multiply(0.7) }));
        let icon = match o {
            Some(o) => super::shown_icon(m, o),
            None if gone => icons::DELETE,
            None => icons::MAP,
        };
        icons::paint(ui.painter(), Rect::from_center_size(at, Vec2::splat(19.0)), icon, v.text_color(), 1.3);
        let resp = resp.on_hover_text(visual(&label));
        if resp.clicked() && !gone {
            *only = c.object.clone();
        }
    }

    /// What has to do with a kind, for a row of a list elsewhere.
    pub(super) fn memory_icon(k: MemoryKind) -> &'static str {
        kind_icon_of(k)
    }
}

/// A name in up to two lines below something, in the middle of it.
fn name_below(ui: &Ui, at: Pos2, name: &str, width: f32, weak: bool) {
    let v = ui.visuals();
    let ink = if weak { v.weak_text_color() } else { v.text_color() };
    let mut job = egui::text::LayoutJob::single_section(visual(name), egui::TextFormat { font_id: FontId::proportional(12.5), color: ink, italics: weak, ..Default::default() });
    job.halign = egui::Align::Center;
    job.wrap = egui::text::TextWrapping { max_width: width.clamp(110.0, 180.0), max_rows: 2, ..Default::default() };
    let g = ui.painter().layout_job(job);
    // a line can go through there
    ui.painter().rect_filled(g.rect.translate(at.to_vec2()).expand2(vec2(3.0, 0.0)), 3.0, v.panel_fill.gamma_multiply(0.85));
    ui.painter().galley(at, g, ink);
}

fn dashed(p: &egui::Painter, at: Pos2, r: f32, ink: Color32) {
    let all: Vec<Pos2> = (0..=36).map(|i| { let a = std::f32::consts::TAU * i as f32 / 36.0; at + vec2(a.cos(), a.sin()) * r }).collect();
    p.extend(egui::Shape::dashed_line(&all, Stroke::new(1.5, ink), 4.0, 3.5));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_on_the_map_lies_on_something_else() {
        for sizes in [vec![1, 2, 3], vec![0; 20], vec![60, 1, 5, 500, 12, 0, 7, 33], vec![8; 40]] {
            for width in [60.0, 400.0, 900.0, 1600.0] {
                let (l, high) = rows(&sizes, width);
                assert_eq!(l.len(), sizes.len());
                for (i, a) in l.iter().enumerate() {
                    assert!(a.at.y + a.far < high && a.dots.len() == sizes[i].min(MOST_DOTS));
                    for b in &l[i + 1..] {
                        assert!(a.at.distance(b.at) >= a.far + b.far, "{width}: {} {}", a.far, b.far);
                    }
                    for (k, d) in a.dots.iter().enumerate() {
                        assert!(d.length() >= MIDDLE + DOT);
                        assert!(a.dots[k + 1..].iter().all(|e| (*e - *d).length() >= 2.0 * DOT - 0.5), "{}", a.dots.len());
                    }
                }
            }
        }
    }
}
