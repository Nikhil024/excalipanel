//! The page that shows the whole model by itself, whether it's drawn anywhere or not. What's selected in it can be changed at the side.

use super::inspector::parent_name;
use super::{App, Page};
use crate::architecture::overlay::Overlay;
use crate::architecture::{Connection, Graph, Id, Kind, Model, ObjectKind, view};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::ui::{accent, icon_button, search_box};
use egui::{Color32, FontId, Pos2, Rect, RichText, Sense, Stroke, Ui, UiBuilder, Vec2, pos2, vec2};
use std::collections::{HashMap, HashSet};

pub struct Viewer {
    /// Those that show what's in them. Domains always do.
    open: HashSet<Id>,
    selected: Option<Id>,
    connection: Option<Id>,
    /// Whether the side has what can be changed of it, and not what it's connected with.
    details: bool,
    offset: Vec2,
    zoom: f32,
    /// Whether all of it is to be in view next.
    fit: bool,
    search: String,
}

impl Viewer {
    /// What the side is about.
    pub(super) fn chosen(&self) -> Option<&Id> {
        self.connection.as_ref().or(self.selected.as_ref())
    }

    /// Has all of it be in view, as there's more or less room now.
    pub(super) fn see_all(&mut self) {
        self.fit = true;
    }

    /// Shows what's in these.
    pub(super) fn open_all(&mut self, ids: impl IntoIterator<Item = Id>) {
        self.open.extend(ids);
        self.fit = true;
    }
}

impl Default for Viewer {
    fn default() -> Self {
        Viewer { open: HashSet::new(), selected: None, connection: None, details: false, offset: Vec2::ZERO, zoom: 1.0, fit: true, search: String::new() }
    }
}

const BOX: Vec2 = vec2(170.0, 74.0);
const GAP: f32 = 26.0;
const HEAD: f32 = 34.0;

/// Where everything is, outer boxes first. An object that isn't open stands for all that's in it.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Layout {
    pub boxes: Vec<(Id, Rect)>,
    /// What's shown, by all that it stands for.
    pub holder: HashMap<Id, Id>,
}

impl Layout {
    pub fn rect(&self, id: &str) -> Option<Rect> {
        self.boxes.iter().find(|b| b.0 == id).map(|b| b.1)
    }
}

/// Puts all objects of a model, or of a domain, in a grid. The same model is always laid out the same way.
pub fn layout(m: &Model, g: &Graph, domain: Option<&str>, open: &HashSet<Id>) -> Layout {
    fn inside(m: &Model, g: &Graph, id: &str) -> Vec<Id> {
        g.children(id).iter().filter(|c| m.objects[*c].kind != ObjectKind::Group).cloned().collect()
    }
    fn is_open(m: &Model, open: &HashSet<Id>, id: &str) -> bool {
        open.contains(id) || m.objects[id].kind == ObjectKind::Root
    }
    /// The rows of what's in something, with the size of each.
    fn rows(m: &Model, g: &Graph, open: &HashSet<Id>, id: &str) -> (Vec<Vec<(Id, Vec2)>>, Vec2) {
        let all: Vec<(Id, Vec2)> = inside(m, g, id).into_iter().map(|c| { let s = size(m, g, open, &c); (c, s) }).collect();
        let columns = (all.len() as f32).sqrt().ceil().max(1.0) as usize;
        let rows: Vec<Vec<(Id, Vec2)>> = all.chunks(columns).map(<[_]>::to_vec).collect();
        let width = |r: &Vec<(Id, Vec2)>| r.iter().map(|c| c.1.x + GAP).sum::<f32>() - GAP;
        let height = |r: &Vec<(Id, Vec2)>| r.iter().map(|c| c.1.y).fold(0.0, f32::max);
        let w = rows.iter().map(width).fold(0.0, f32::max);
        let h = rows.iter().map(|r| height(r) + GAP).sum::<f32>();
        (rows, vec2(w, h))
    }
    fn size(m: &Model, g: &Graph, open: &HashSet<Id>, id: &str) -> Vec2 {
        if !is_open(m, open, id) || inside(m, g, id).is_empty() {
            return BOX;
        }
        let (_, s) = rows(m, g, open, id);
        vec2(s.x + 2.0 * GAP, s.y + HEAD + 8.0).max(BOX)
    }
    fn put(m: &Model, g: &Graph, open: &HashSet<Id>, id: &str, at: Pos2, out: &mut Layout) {
        out.boxes.push((id.into(), Rect::from_min_size(at, size(m, g, open, id))));
        if !is_open(m, open, id) {
            for i in g.with_inside(id) {
                out.holder.insert(i, id.into());
            }
            return;
        }
        out.holder.insert(id.into(), id.into());
        let mut y = at.y + HEAD + 8.0;
        for r in rows(m, g, open, id).0 {
            let mut x = at.x + GAP;
            let height = r.iter().map(|c| c.1.y).fold(0.0, f32::max);
            for (c, s) in r {
                put(m, g, open, &c, pos2(x, y), out);
                x += s.x + GAP;
            }
            y += height + GAP;
        }
    }
    let mut out = Layout::default();
    let mut domains: Vec<_> = m.domains.values().filter(|d| domain.is_none_or(|w| w == d.id)).collect();
    domains.sort_by(|a, b| a.order.total_cmp(&b.order).then_with(|| a.name.cmp(&b.name)));
    let mut x = 0.0;
    for d in domains {
        put(m, g, open, &d.root, pos2(x, 0.0), &mut out);
        x += size(m, g, open, &d.root).x + 2.0 * GAP;
    }
    out
}

/// The lines between what's shown: which connections each stands for, and whether they're all of things inside.
pub fn lines(m: &Model, l: &Layout) -> Vec<(Id, Id, Vec<Id>, bool)> {
    lines_of(m, l, &|_| true)
}

/// The same, only for some connections.
fn lines_of(m: &Model, l: &Layout, wanted: &dyn Fn(&Connection) -> bool) -> Vec<(Id, Id, Vec<Id>, bool)> {
    let mut all: Vec<(Id, Id, Vec<Id>, bool)> = vec![];
    let mut known: HashMap<(&Id, &Id), usize> = HashMap::new();
    for c in m.connections.values().filter(|c| wanted(c)) {
        let (Some(a), Some(b)) = (l.holder.get(&c.from), l.holder.get(&c.to)) else { continue };
        if a == b || m.is_within(a, b) || m.is_within(b, a) {
            continue;
        }
        let lower = *a != c.from || *b != c.to;
        match known.get(&(a, b)) {
            Some(i) => {
                let x = &mut all[*i];
                x.2.push(c.id.clone());
                x.3 &= lower;
            }
            None => {
                known.insert((a, b), all.len());
                all.push((a.clone(), b.clone(), vec![c.id.clone()], lower));
            }
        }
    }
    all
}

/// What filters leave of a model.
struct Look {
    overlay: Overlay,
    hidden: HashSet<Id>,
    fits: HashSet<Id>,
}

impl Look {
    fn new(m: &Model, overlay: Overlay) -> Look {
        let hidden = overlay.hidden(m);
        let fits = if overlay.focus.is_empty() { HashSet::new() } else { m.objects.values().filter(|o| overlay.fits_object(m, o)).map(|o| o.id.clone()).collect() };
        Look { overlay, hidden, fits }
    }

    fn fits(&self, id: &str) -> bool {
        self.overlay.focus.is_empty() || self.fits.contains(id)
    }

    /// No line is left whose ends aren't there.
    fn shows(&self, c: &Connection) -> bool {
        !self.overlay.hides_connection(c) && !self.hidden.contains(&c.from) && !self.hidden.contains(&c.to)
    }
}

impl App {
    /// Shows an object in the viewer, with all that it's in opened.
    pub fn show_in_viewer(&mut self, id: &str) {
        self.turn_to(Page::Viewer);
        let hidden = self.session().is_some_and(|s| self.overlay().hidden(s.model()).contains(id));
        if hidden {
            self.tell(t("arch.filters_hide_it", "It's here, but the filters hide it"));
        }
        let above = self.session().map(|s| s.model().above(id)).unwrap_or_default();
        let v = &mut self.architecture.viewer;
        v.open.extend(above.iter().map(|o| o.id.clone()));
        (v.selected, v.connection, v.fit) = (Some(id.into()), None, true);
    }

    pub(super) fn viewer_page(&mut self, ui: &mut Ui) {
        let Some(s) = self.session() else { return };
        let (m, g) = (s.model().clone(), s.graph().clone());
        let domain = self.chosen_domain();
        let v = &mut self.architecture.viewer;
        v.open.retain(|o| m.objects.contains_key(o));
        v.selected = v.selected.take().filter(|o| m.objects.contains_key(o));
        v.connection = v.connection.take().filter(|c| m.connections.contains_key(c));
        let mut fit = std::mem::take(&mut v.fit);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let v = &mut self.architecture.viewer;
            let e = search_box(ui, &mut v.search, t("arch.find_in_viewer", "Find an object..."), 220.0);
            if e.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) && !v.search.trim().is_empty() {
                let wanted = crate::architecture::plain_name(&v.search);
                let fits = m.objects.values().filter(|o| !matches!(o.kind, ObjectKind::Root | ObjectKind::Group));
                let fits = fits.filter_map(|o| Some((super::choose::rank(&crate::architecture::plain_name(&o.name), &wanted)?, o)));
                if let Some(o) = fits.min_by_key(|f| f.0).map(|f| f.1.id.clone()) {
                    self.show_in_viewer(&o);
                    fit = true;
                }
            }
            ui.scope(|ui| {
                ui.set_max_width(180.0);
                self.domain_pick(ui, "domain of the viewer");
            });
            self.filters_button(ui);
            let v = &mut self.architecture.viewer;
            if ui.button(t("arch.open_all", "Open all")).clicked() {
                v.open = m.objects.values().filter(|o| !g.children(&o.id).is_empty()).map(|o| o.id.clone()).collect();
                fit = true;
            }
            if ui.button(t("arch.close_all", "Close all")).clicked() {
                v.open.clear();
                fit = true;
            }
            if icon_button(ui, icons::FRAME, t("arch.see_all", "See all of it"), false, true, 28.0, "").clicked() {
                fit = true;
            }
        });
        ui.add_space(8.0);
        // all of it, so that what's hidden leaves its place free, and is there again afterwards
        let l = layout(&m, &g, domain.as_deref(), &self.architecture.viewer.open);
        let look = Look::new(&m, self.overlay());
        let v = &mut self.architecture.viewer;
        v.selected = v.selected.take().filter(|o| !look.hidden.contains(o));
        v.connection = v.connection.take().filter(|c| look.shows(&m.connections[c]));
        let whole = ui.available_rect_before_wrap();
        let v = &self.architecture.viewer;
        let about = v.selected.is_some() || v.connection.is_some();
        let mut area = whole.with_max_x(whole.right() - if about { 290.0 } else { 0.0 });
        let at = area.min;
        if self.architecture.filters.open {
            area.min.x += super::filters::WIDTH + 12.0;
        } else if !self.architecture.filters.overlay.is_empty() {
            area.min.y += 44.0;
        }
        if m.objects.values().all(|o| matches!(o.kind, ObjectKind::Root | ObjectKind::Group)) {
            ui.label(RichText::new(t("arch.nothing_in_model", "There's nothing in the model yet.")).weak());
        }
        self.viewer_canvas(ui, (&m, &g), &l, &look, area, fit);
        let here = |id: &Id| domain.as_ref().is_none_or(|d| m.objects.get(id).is_some_and(|o| o.domain == *d));
        let objects = m.objects.values().filter(|o| !matches!(o.kind, ObjectKind::Root | ObjectKind::Group) && here(&o.id)).map(|o| o.id.clone()).collect();
        let connections = m.connections.values().filter(|c| here(&c.from) || here(&c.to)).map(|c| c.id.clone()).collect();
        self.show_filters(ui.ctx(), at, 24.0, Some((objects, connections)));
        if about {
            let r = Rect::from_min_max(pos2(area.right() + 10.0, whole.top()), whole.max);
            let mut ui = ui.new_child(UiBuilder::new().max_rect(r).id_salt("about"));
            self.viewer_facts(&mut ui, &m, &g, &look);
        }
    }

    fn viewer_canvas(&mut self, ui: &mut Ui, (m, g): (&Model, &Graph), l: &Layout, look: &Look, area: Rect, fit: bool) {
        let resp = ui.interact(area, ui.scope_id().with("viewer canvas"), Sense::click_and_drag());
        let dark = self.prefs.dark;
        let v = &mut self.architecture.viewer;
        let all = l.boxes.iter().fold(Rect::NOTHING, |r, b| r.union(b.1));
        if fit && all.is_positive() {
            let to = area.shrink(16.0);
            v.zoom = (to.width() / all.width()).min(to.height() / all.height()).clamp(0.15, 1.2);
            v.offset = to.min - area.min - all.min.to_vec2() * v.zoom + (to.size() - all.size() * v.zoom).max(Vec2::ZERO) / 2.0;
            if let Some(r) = v.selected.as_ref().and_then(|s| l.rect(s)).filter(|_| v.zoom < 0.5) {
                v.zoom = 0.8;
                v.offset = area.size() / 2.0 - r.center().to_vec2() * v.zoom;
            }
        }
        if resp.dragged() {
            v.offset += resp.drag_delta();
        }
        if resp.hovered() {
            let (scroll, zoom, at) = ui.input(|i| (i.smooth_scroll_delta(), i.zoom_delta(), i.pointer.hover_pos()));
            v.offset += scroll;
            if let Some(p) = at.filter(|_| zoom != 1.0) {
                let new = (v.zoom * zoom).clamp(0.1, 3.0);
                let q = p - area.min;
                v.offset = q - (q - v.offset) * (new / v.zoom);
                v.zoom = new;
            }
        }
        let (offset, zoom) = (v.offset, v.zoom);
        let to_screen = |r: Rect| Rect::from_min_max(area.min + offset + r.min.to_vec2() * zoom, area.min + offset + r.max.to_vec2() * zoom);
        let pointer = ui.input(|i| i.pointer.hover_pos()).filter(|p| area.contains(*p) && resp.contains_pointer());
        let below = pointer.and_then(|p| l.boxes.iter().rev().find(|b| to_screen(b.1).contains(p) && m.objects[&b.0].kind != ObjectKind::Root && !look.hidden.contains(&b.0))).map(|b| b.0.clone());
        let selected = v.selected.clone().and_then(|s| l.holder.get(&s).cloned());
        let (lit, connection) = (below.clone().or(selected.clone()), v.connection.clone());
        let p = ui.painter_at(area);
        let visuals = ui.visuals().clone();
        p.rect(area, 8.0, visuals.extreme_bg_color, visuals.window_stroke, egui::StrokeKind::Inside);
        let rgb = |s: &str| {
            let c = crate::color::resolve(s, dark);
            Color32::from_rgb(c.0, c.1, c.2)
        };
        let lines = lines_of(m, l, &|c| look.shows(c));
        let near: HashSet<&Id> = lines.iter().filter(|x| lit.as_ref().is_some_and(|l| x.0 == *l || x.1 == *l)).flat_map(|x| [&x.0, &x.1]).collect();
        let mut out = None;
        for (id, r) in &l.boxes {
            let o = &m.objects[id];
            let r = to_screen(*r);
            if !area.intersects(r) || look.hidden.contains(id) {
                continue;
            }
            let title = m.name_of(Kind::Object, id);
            let font = |size: f32| FontId::proportional((size * zoom).clamp(2.0, 40.0));
            if o.kind == ObjectKind::Root {
                p.rect_stroke(r, 12.0 * zoom, Stroke::new(1.0, visuals.weak_text_color()), egui::StrokeKind::Inside);
                p.text(r.min + vec2(GAP, 12.0) * zoom, egui::Align2::LEFT_TOP, visual(&title), font(16.0), visuals.text_color());
                continue;
            }
            let (stroke, fill_color) = view::colors(o);
            let open = self.architecture.viewer.open.contains(id) && !g.children(id).is_empty();
            let dim = lit.is_some() && lit.as_ref() != Some(id) && !near.contains(id) && !open;
            // what's closed stands for all that's in it
            let fits = look.fits(id) || !open && g.with_inside(id).iter().any(|i| look.fits(i) && !look.hidden.contains(i));
            let a = if dim { 0.35 } else { 1.0 } * super::filters::strength(Color32::WHITE, fits).a() as f32 / 255.0;
            let back = if open { rgb(fill_color).gamma_multiply(0.25) } else { rgb(fill_color).gamma_multiply(a) };
            let on = selected.as_ref() == Some(id);
            let line = if on { Stroke::new(3.0, accent(dark)) } else { Stroke::new(1.5, rgb(stroke).gamma_multiply(a)) };
            p.rect(r, 8.0 * zoom, back, line, egui::StrokeKind::Inside);
            let ink = visuals.text_color().gamma_multiply(a);
            let text = |s: String, size: f32, width: f32| {
                let mut job = egui::text::LayoutJob::simple_singleline(s, font(size), ink);
                job.wrap = egui::text::TextWrapping::truncate_at_width(width * zoom);
                p.layout_job(job)
            };
            let inside = g.children(id).iter().filter(|c| !look.hidden.contains(*c)).count();
            let width = r.width() / zoom - if inside > 0 { 52.0 } else { 20.0 };
            p.galley(r.min + vec2(10.0, 9.0) * zoom, text(visual(&title), 14.0, width), ink);
            if !open {
                p.galley(r.min + vec2(10.0, 32.0) * zoom, text(view::type_name(m, o), 11.0, 150.0), ink);
            }
            if inside > 0 {
                let b = Rect::from_min_size(pos2(r.right() - 40.0 * zoom, r.top() + 6.0 * zoom), vec2(34.0, 22.0) * zoom);
                let label = if open { fill("arch.close_it", "Close {name}", &[("name", &title)]) } else { fill("arch.open_it", "Open {name}", &[("name", &title)]) };
                let resp = ui.interact(b.intersect(area), ui.scope_id().with(("open", id)), Sense::click());
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &label));
                p.rect(b, 5.0 * zoom, visuals.panel_fill, visuals.window_stroke, egui::StrokeKind::Inside);
                let sign = if open { "–".to_string() } else { format!("+{inside}") };
                p.text(b.center(), egui::Align2::CENTER_CENTER, sign, font(12.0), visuals.text_color());
                if resp.on_hover_text(label).clicked() {
                    out = Some((id.clone(), true));
                }
            }
        }
        // only those of what's pointed at, or it'd be a tangle
        for (a, b, connections, lower) in &lines {
            let chosen = connection.as_ref().is_some_and(|c| connections.contains(c));
            if !chosen && !lit.as_ref().is_some_and(|l| a == l || b == l) {
                continue;
            }
            let (Some(ra), Some(rb)) = (l.rect(a), l.rect(b)) else { continue };
            let (ra, rb) = (to_screen(ra), to_screen(rb));
            let (s, e) = (edge_of(ra, rb.center()), edge_of(rb, ra.center()));
            let fits = connections.iter().any(|c| look.overlay.fits_connection(&m.connections[c])) || look.fits(a) && look.fits(b);
            let color = super::filters::strength(accent(dark), fits);
            let line = Stroke::new(if chosen { 3.0 } else { 2.0 }, color);
            if *lower {
                p.extend(egui::Shape::dashed_line(&[s, e], line, 6.0, 4.0));
            } else {
                p.line_segment([s, e], line);
            }
            let d = (e - s).normalized();
            let n = vec2(-d.y, d.x);
            p.add(egui::Shape::convex_polygon(vec![e, e - d * 11.0 + n * 5.0, e - d * 11.0 - n * 5.0], color, Stroke::NONE));
            let first = m.connections[&connections[0]].name.clone();
            let text = match connections.len() {
                1 => first,
                n => fill("arch.so_many_connections", "{count} connections", &[("count", &n.to_string())]),
            };
            if !text.is_empty() {
                let g = p.layout_no_wrap(visual(&text), FontId::proportional(12.0), visuals.text_color());
                let at = Rect::from_center_size(s + (e - s) * 0.5, g.size() + vec2(8.0, 4.0));
                p.rect(at, 4.0, visuals.panel_fill, visuals.window_stroke, egui::StrokeKind::Inside);
                p.galley(at.min + vec2(4.0, 2.0), g, visuals.text_color());
            }
        }
        let v = &mut self.architecture.viewer;
        match out {
            Some((id, _)) => {
                if !v.open.remove(&id) {
                    v.open.insert(id);
                }
                v.fit = true;
            }
            None if resp.double_clicked() => {
                if let Some(id) = below.filter(|b| !g.children(b).is_empty()) {
                    if !v.open.remove(&id) {
                        v.open.insert(id);
                    }
                    v.fit = true;
                }
            }
            None if resp.clicked() => (v.selected, v.connection) = (below, None),
            None => {}
        }
    }

    /// What's selected, with its connections and where it's drawn.
    fn viewer_facts(&mut self, ui: &mut Ui, m: &Model, g: &Graph, look: &Look) {
        let (selected, connection) = (self.architecture.viewer.selected.clone(), self.architecture.viewer.connection.clone());
        let mut to = None;
        if connection.is_some() || selected.is_some() {
            ui.horizontal(|ui| {
                let on = &mut self.architecture.viewer.details;
                ui.selectable_value(on, false, t("arch.at_a_glance", "At a glance"));
                ui.selectable_value(on, true, t("arch.details", "Details"));
            });
            ui.add_space(4.0);
        }
        if self.architecture.viewer.details {
            let about = connection.map(|c| (Kind::Connection, c)).or(selected.map(|o| (Kind::Object, o)));
            if let Some((kind, id)) = about {
                egui::ScrollArea::vertical().auto_shrink(false).id_salt("details").show(ui, |ui| {
                    ui.set_width(ui.available_width() - 10.0);
                    ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                    self.about_rows(ui, kind, std::slice::from_ref(&id));
                });
            }
            return;
        }
        if let Some(c) = &connection {
            let r = ui.available_rect_before_wrap();
            let mut child = ui.new_child(UiBuilder::new().max_rect(r.with_max_y(r.top() + 210.0)).id_salt("connection"));
            if self.connection_facts(&mut child, m, c, &mut to) {
                return;
            }
            ui.add_space(218.0);
        }
        if let Some(o) = selected.as_ref().and_then(|s| m.objects.get(s)) {
            ui.label(RichText::new(visual(&o.name)).size(17.0).strong());
            ui.label(RichText::new(format!("{} · {}", view::type_name(m, o), visual(&parent_name(m, o)))).size(12.0).weak());
            if !o.caption.is_empty() {
                ui.label(visual(&o.caption));
            }
            ui.horizontal_wrapped(|ui| {
                for d in g.shown_in(&o.id) {
                    let name = m.name_of(Kind::Diagram, d);
                    if ui.button(fill("arch.show_on", "Show on {name}", &[("name", &name)])).clicked() {
                        self.show_where(Kind::Object, &o.id, Some(d));
                    }
                }
                if g.shown_in(&o.id).is_empty() {
                    ui.label(RichText::new(t("arch.on_none", "That isn't on any diagram")).size(12.0).weak());
                }
                if ui.button(t("arch.dependencies", "Dependencies")).clicked() {
                    self.show_dependencies(&o.id);
                }
            });
            ui.add_space(6.0);
            let mut all = crate::architecture::dependencies(m, g, &o.id);
            all.retain(|d| look.shows(&d.connection));
            ui.label(RichText::new(format!("{} ({})", t("arch.connections", "Connections"), all.len())).strong());
            egui::ScrollArea::vertical().auto_shrink(false).id_salt("list").show(ui, |ui| {
                for d in &all {
                    let on = connection.as_ref() == Some(&d.connection.id);
                    let mut name = super::inspector::connection_name(m, &d.connection.id);
                    if d.lower {
                        name += &format!(" · {}", t("arch.inside", "inside"));
                    }
                    if ui.add(egui::Button::selectable(on, visual(&name)).truncate()).clicked() {
                        self.architecture.viewer.connection = (!on).then(|| d.connection.id.clone());
                    }
                }
            });
        }
        if let Some(o) = to {
            self.show_in_viewer(&o);
        }
    }
}

/// Where a line from the middle of a box to somewhere else leaves it.
fn edge_of(r: Rect, to: Pos2) -> Pos2 {
    let d = to - r.center();
    let half = r.size() / 2.0;
    let k = (half.x / d.x.abs().max(0.01)).min(half.y / d.y.abs().max(0.01)).min(1.0);
    r.center() + d * k
}
