//! Toolbar, property panel, menus and dialogs.

use crate::app::{App, Ask, Dialog, Page, Preview, Tool, file_name, is_web, web_address};
use crate::color;
use crate::editor::{Align, ArrowType, Ids, Order, arrow_type, stroke_width};
use crate::export;
use crate::icons;
use crate::keys::Action;
use crate::lang::{fill_plain, is_rtl, lines, plain, t};
use crate::model::{Element, Kind, Roundness};
use crate::note;
use crate::text;
use egui::{Align2, Color32, Context, CornerRadius, Frame, Margin, Rect, RichText, Sense, Stroke, Ui, Vec2, vec2};
use serde_json::json;
use std::sync::Arc;

pub fn accent(dark: bool) -> Color32 {
    if dark { Color32::from_rgb(0xa8, 0xa5, 0xff) } else { Color32::from_rgb(0x69, 0x65, 0xdb) }
}

/// The name a drawing font is registered under.
pub fn font_family(id: i64) -> egui::FontFamily {
    let known = text::FONTS.iter().any(|f| f.0 == id);
    egui::FontFamily::Name(if known { id.to_string() } else { "5".into() }.into())
}

pub fn setup(ctx: &Context) {
    let mut fonts = egui::FontDefinitions::default();
    #[allow(unused_mut)]
    let mut fallback = fonts.families[&egui::FontFamily::Proportional].clone();
    #[cfg(not(windows))]
    {
        fonts.font_data.insert("emoji".into(), Arc::new(egui::FontData::from_static(text::EMOJI)));
        fallback.push("emoji".into());
    }
    for (id, _) in text::FONTS {
        let mut names = vec![];
        for (i, bytes) in text::family_files(id).into_iter().enumerate() {
            let name = format!("{id}-{i}");
            fonts.font_data.insert(name.clone(), Arc::new(egui::FontData::from_static(bytes)));
            names.push(name);
        }
        names.extend(fallback.clone());
        if id == 6 {
            fonts.families.insert(egui::FontFamily::Proportional, names.clone());
        }
        fonts.families.insert(egui::FontFamily::Name(id.to_string().into()), names);
    }
    ctx.set_fonts(fonts);
    ctx.options_mut(|o| o.zoom_with_keyboard = false);
}

pub fn apply_theme(ctx: &Context, dark: bool) {
    let current = ctx.theme() == egui::Theme::Dark;
    let key = egui::Id::unique("theme applied");
    if ctx.data(|d| d.get_temp::<bool>(key)) == Some(dark) && current == dark {
        return;
    }
    ctx.data_mut(|d| d.insert_temp(key, dark));
    ctx.set_theme(if dark { egui::Theme::Dark } else { egui::Theme::Light });
    let mut v = if dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    let (panel, text, subtle, active) = if dark {
        (0x232329, 0xe3e3e8, 0x31303b, 0x403e6a)
    } else {
        (0xffffff, 0x1b1b1f, 0xf1f0ff, 0xe0dfff)
    };
    let rgb = |c: u32| Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8);
    v.panel_fill = rgb(panel);
    v.window_fill = rgb(panel);
    v.window_stroke = Stroke::new(1.0, if dark { Color32::from_white_alpha(16) } else { Color32::from_black_alpha(16) });
    v.window_corner_radius = CornerRadius::same(8);
    v.menu_corner_radius = CornerRadius::same(8);
    v.override_text_color = Some(rgb(text));
    v.selection.bg_fill = accent(dark).gamma_multiply(0.35);
    v.selection.stroke = Stroke::new(1.0, accent(dark));
    v.text_edit_bg_color = Some(rgb(if dark { 0x1b1b20 } else { 0xf3f3f7 }));
    v.widgets.inactive.weak_bg_fill = rgb(subtle);
    v.widgets.inactive.bg_fill = rgb(subtle);
    v.widgets.hovered.weak_bg_fill = rgb(active);
    v.widgets.hovered.bg_fill = rgb(active);
    v.widgets.hovered.bg_stroke = Stroke::NONE;
    v.widgets.active.weak_bg_fill = rgb(active);
    v.widgets.active.bg_fill = rgb(active);
    v.widgets.open.weak_bg_fill = rgb(active);
    for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.corner_radius = CornerRadius::same(6);
        w.expansion = 0.0;
    }
    ctx.set_visuals_of(if dark { egui::Theme::Dark } else { egui::Theme::Light }, v);
}

pub fn island(ui: &Ui) -> Frame {
    let shadow = egui::Shadow { offset: [0, 2], blur: 10, spread: 0, color: Color32::from_black_alpha(28) };
    Frame::new()
        .fill(ui.visuals().panel_fill)
        .stroke(ui.visuals().window_stroke)
        .corner_radius(8)
        .inner_margin(Margin::same(4))
        .shadow(shadow)
}

/// A square button with an icon. `hint` is the little number in its corner.
pub fn icon_button(ui: &mut Ui, icon: &str, label: &str, on: bool, enabled: bool, size: f32, hint: &str) -> egui::Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (r, resp) = ui.allocate_exact_size(vec2(size, size), sense);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, enabled, on, label));
    let v = ui.visuals();
    if on {
        ui.painter().rect_filled(r, 6.0, v.widgets.active.bg_fill);
    } else if resp.hovered() && enabled {
        ui.painter().rect_filled(r, 6.0, v.widgets.inactive.bg_fill);
    }
    if resp.has_focus() {
        ui.painter().rect_stroke(r, 6.0, v.selection.stroke, egui::StrokeKind::Inside);
    }
    let mut color = v.text_color();
    if on {
        color = if v.dark_mode { accent(true) } else { Color32::from_rgb(0x03, 0x00, 0x64) };
    }
    if !enabled {
        color = color.gamma_multiply(0.3);
    }
    let inner = Rect::from_center_size(r.center(), vec2(size, size) * 0.55);
    icons::paint(ui.painter(), inner, icon, color, 1.3);
    if !hint.is_empty() {
        let at = r.right_bottom() - vec2(3.0, 1.0);
        ui.painter().text(at, Align2::RIGHT_BOTTOM, hint, egui::FontId::proportional(9.0), color.gamma_multiply(0.55));
    }
    resp.on_hover_text(label)
}

pub struct ToolInfo {
    pub tool: Tool,
    icon: &'static str,
    /// The original's text, and ours in English.
    pub name: (&'static str, &'static str),
}

impl ToolInfo {
    pub fn name(&self) -> &'static str {
        t(self.name.0, self.name.1)
    }
}

/// Every tool, in the order of the toolbar.
pub const TOOLS: [ToolInfo; 19] = {
    const fn tool(tool: Tool, icon: &'static str, key: &'static str, name: &'static str) -> ToolInfo {
        ToolInfo { tool, icon, name: (key, name) }
    }
    [
        tool(Tool::Hand, icons::HAND, "toolBar.hand", "Hand (panning tool)"),
        tool(Tool::Select, icons::SELECT, "toolBar.selection", "Selection"),
        tool(Tool::Lasso, icons::LASSO, "toolBar.lasso", "Lasso selection"),
        tool(Tool::Rectangle, icons::RECTANGLE, "toolBar.rectangle", "Rectangle"),
        tool(Tool::Diamond, icons::DIAMOND, "toolBar.diamond", "Diamond"),
        tool(Tool::Ellipse, icons::ELLIPSE, "toolBar.ellipse", "Ellipse"),
        tool(Tool::Arrow, icons::ARROW, "toolBar.arrow", "Arrow"),
        tool(Tool::Line, icons::LINE, "toolBar.line", "Line"),
        tool(Tool::Draw, icons::PENCIL, "toolBar.freedraw", "Draw"),
        tool(Tool::Sketch, icons::SKETCH, "toolBar.autoshape", "Draw to shape"),
        tool(Tool::Text, icons::TEXT, "toolBar.text", "Text"),
        tool(Tool::Note, icons::NOTE, "toolBar.stickynote", "Sticky note"),
        tool(Tool::Image, icons::IMAGE, "toolBar.image", "Insert image"),
        tool(Tool::Frame, icons::FRAME, "toolBar.frame", "Frame tool"),
        tool(Tool::Embed, icons::EMBED, "toolBar.embeddable", "Web embed"),
        tool(Tool::Fill, icons::BUCKET, "toolBar.bucketfill", "Bucket fill"),
        tool(Tool::Eraser, icons::ERASER, "toolBar.eraser", "Eraser"),
        tool(Tool::Laser, icons::LASER, "toolBar.laser", "Laser pointer"),
        tool(Tool::Diagram, icons::DIAGRAM, "labels.textToDiagram", "Text to diagram"),
    ]
};

/// How high the menu bar is.
pub const BAR: f32 = 32.0;
/// How high the tabs are.
const TABS: f32 = 32.0;
/// Where the canvas starts to be free.
pub const TOP: f32 = BAR + TABS;
/// The colour of what went wrong.
pub const BAD: Color32 = Color32::from_rgb(0xe0, 0x31, 0x31);
/// The same on something dark.
pub const BAD_IN_DARK: Color32 = Color32::from_rgb(0xff, 0xa8, 0xa5);

const DONATE: &str = "https://ko-fi.com/venom21";
pub const ISSUES: &str = "https://github.com/Venom-a/excalidraw-rs/issues";

/// A name with its shortcut behind it.
pub fn with_keys(name: &str, keys: &str) -> String {
    if keys.is_empty() { name.into() } else { format!("{name} ({keys})") }
}

/// The bucket always has a colour.
const PAINT_PICKS: [&str; 5] = ["#ffffff", "#ffc9c9", "#b2f2bb", "#a5d8ff", "#ffec99"];

const HEADS: [(&str, &str, &str); 15] = [
    ("", "labels.arrowhead_none", "None"),
    ("arrow", "labels.arrowhead_arrow", "Arrow"),
    ("triangle", "labels.arrowhead_triangle", "Triangle"),
    ("triangle_outline", "labels.arrowhead_triangle_outline", "Triangle (outline)"),
    ("circle", "labels.arrowhead_circle", "Circle"),
    ("circle_outline", "labels.arrowhead_circle_outline", "Circle (outline)"),
    ("diamond", "labels.arrowhead_diamond", "Diamond"),
    ("diamond_outline", "labels.arrowhead_diamond_outline", "Diamond (outline)"),
    ("bar", "labels.arrowhead_bar", "Bar"),
    ("cardinality_one", "labels.arrowhead_cardinality_one", "One"),
    ("cardinality_many", "labels.arrowhead_cardinality_many", "Many"),
    ("cardinality_one_or_many", "labels.arrowhead_cardinality_one_or_many", "One or many"),
    ("cardinality_exactly_one", "labels.arrowhead_cardinality_exactly_one", "Exactly one"),
    ("cardinality_zero_or_one", "labels.arrowhead_cardinality_zero_or_one", "Zero or one"),
    ("cardinality_zero_or_many", "labels.arrowhead_cardinality_zero_or_many", "Zero or many"),
];

/// What can be done right now, with keys that are shown in boxes.
struct Hint {
    /// Has a character from a private range, starting at [`KEY`], where each key goes.
    text: String,
    keys: Vec<String>,
}

const KEY: u32 = 0xe000;

impl Hint {
    fn new(text: &str, keys: &[(&str, &str)]) -> Self {
        // as on a web page, a line only ends where there's no room
        let mut text = text.replace('\n', " ");
        for (i, (name, _)) in keys.iter().enumerate() {
            let c = char::from_u32(KEY + i as u32).expect("a private character").to_string();
            text = text.replace(&format!("{{{{{name}}}}}"), &c).replace(&format!("{{{name}}}"), &c);
        }
        // as they're called on the user's keyboard
        let named = |k: &str| match k {
            "Ctrl" => plain("keys.ctrl", "Ctrl").to_string(),
            "Shift" => plain("keys.shift", "Shift").into(),
            "Alt" => plain("keys.alt", "Alt").into(),
            "Enter" => plain("keys.enter", "Enter").into(),
            "Escape" => plain("keys.escape", "Esc").into(),
            k => k.into(),
        };
        let keys = keys.iter().map(|(_, k)| k.split(" + ").map(named).collect::<Vec<_>>().join(" + ")).collect();
        Hint { text, keys }
    }

    fn key(&self, c: char) -> Option<&String> {
        self.keys.get((c as u32).checked_sub(KEY)? as usize)
    }

    /// The hint in one piece, to be read aloud.
    fn spoken(&self) -> String {
        self.text.chars().map(|c| self.key(c).cloned().unwrap_or(c.into())).collect()
    }

    /// The pieces of a line, and whether they are keys.
    fn pieces(&self, ui: &Ui, line: &str, color: Color32) -> Vec<(Arc<egui::Galley>, bool)> {
        let lay = |s: String, font| ui.painter().layout_no_wrap(s, font, color);
        let mut out = vec![];
        let mut words = String::new();
        for c in line.chars() {
            if let Some(k) = self.key(c) {
                out.push((lay(std::mem::take(&mut words), egui::FontId::proportional(12.0)), false));
                out.push((lay(crate::lang::visual(k), egui::FontId::monospace(10.0)), true));
            } else {
                words.push(c);
            }
        }
        out.push((lay(words, egui::FontId::proportional(12.0)), false));
        out
    }

    /// Centred, in as many lines as it takes.
    fn show(&self, ui: &mut Ui, width: f32) {
        // the space in a key's box, and beside it
        const PAD: f32 = 4.0;
        const GAP: f32 = 1.0;
        const LINE: f32 = 20.0;
        let color = Color32::from_gray(if ui.visuals().dark_mode { 0x7a } else { 0xb8 });
        let wide = |pieces: &[(Arc<egui::Galley>, bool)]| -> f32 {
            pieces.iter().map(|(g, key)| g.size().x + if *key { 2.0 * (PAD + GAP) } else { 0.0 }).sum()
        };
        let lines = crate::lang::lines(&self.text, |s| wide(&self.pieces(ui, s, color)) <= width);
        let lines: Vec<_> = lines.lines().map(|l| self.pieces(ui, l, color)).collect();
        let size = vec2(lines.iter().map(|l| wide(l)).fold(0.0, f32::max), LINE * lines.len() as f32);
        let (r, resp) = ui.allocate_exact_size(size, Sense::hover());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, self.spoken()));
        for (i, line) in lines.into_iter().enumerate() {
            let mut x = r.center().x - wide(&line) / 2.0;
            let y = r.top() + (i as f32 + 0.5) * LINE;
            for (g, key) in line {
                let size = g.size();
                let mut at = egui::pos2(x, y - size.y / 2.0);
                x += size.x;
                if key {
                    at.x += PAD + GAP;
                    x += 2.0 * (PAD + GAP);
                    let frame = Rect::from_min_size(at, size).expand2(vec2(PAD, 2.0));
                    ui.painter().rect_stroke(frame, 4.0, Stroke::new(1.0, color), egui::StrokeKind::Inside);
                }
                ui.painter().galley(at, g, color);
            }
        }
    }
}

impl App {
    pub fn show_panels(&mut self, ctx: &Context) {
        let area = |id: &str, align: Align2, x: f32, y: f32| {
            egui::Area::new(egui::Id::unique(id)).anchor(align, vec2(x, y)).constrain(true)
        };
        let screen = ctx.content_rect();
        let mut menus = 0.0;
        area("menu", Align2::LEFT_TOP, 0.0, 0.0).show(ctx, |ui| {
            Frame::new().fill(ui.visuals().panel_fill).inner_margin(Margin::symmetric(6, 3)).show(ui, |ui| {
                ui.set_width(screen.width() - 12.0);
                ui.spacing_mut().interact_size.y = BAR - 6.0;
                menus = self.menu_bar(ui);
            });
            let line = ui.visuals().window_stroke;
            ui.painter().hline(screen.x_range(), BAR, line);
        });
        if self.own_title_bar {
            // above dialogs, as the window can always be moved and closed
            area("title bar", Align2::LEFT_TOP, menus, 0.0).order(egui::Order::Tooltip).show(ctx, |ui| {
                self.title_bar(ui, Rect::from_x_y_ranges(menus..=screen.right(), 0.0..=BAR));
            });
        }
        let height = screen.height() - BAR;
        let (rows, columns) = self.toolbar_size(height);
        let zen = self.prefs.zen;
        // nothing that's for changing the drawing
        let left = if self.view { 0.0 } else { columns as f32 * 34.0 + 6.0 };
        self.close_loose_side(ctx);
        let side = self.shown_side();
        self.canvas.left = left;
        self.canvas.top = if zen { BAR } else { TOP };
        self.canvas.right = if side.is_some() { crate::side::PANEL } else { 0.0 };
        if self.at_home() {
            self.show_toast(ctx);
            self.show_dialog(ctx);
            return;
        }
        if !self.view {
            area("tools", Align2::LEFT_TOP, 0.0, BAR).show(ctx, |ui| {
                let fill = if zen { Color32::TRANSPARENT } else { ui.visuals().panel_fill };
                Frame::new().fill(fill).inner_margin(Margin::same(4)).show(ui, |ui| {
                    ui.set_min_size(vec2(left - 8.0, height - 8.0));
                    self.toolbar(ui, rows, columns);
                });
                if !zen {
                    let line = ui.visuals().window_stroke;
                    ui.painter().vline(left, BAR..=screen.bottom(), line);
                }
            });
        }
        if !zen {
            area("tabs", Align2::LEFT_TOP, left, BAR).show(ctx, |ui| {
                self.tab_strip(ui, Rect::from_x_y_ranges(left..=screen.right(), BAR..=TOP));
            });
        }
        // not pinned, it lies over the rest, and nothing moves for it
        let loose = self.side_is_loose();
        let right = if loose { 0.0 } else { self.canvas.right };
        if let Some(side) = side {
            let left = screen.right() - self.canvas.right;
            let shown = area("side", Align2::LEFT_TOP, left, TOP).show(ctx, |ui| {
                self.side_panel(ui, Rect::from_x_y_ranges(left..=screen.right(), TOP..=screen.bottom()), side);
            });
            if loose {
                ctx.move_to_top(shown.response.layer_id);
            }
        }
        let drawing = (self.tool.kind().is_some() && self.tool != Tool::Frame) || matches!(self.tool, Tool::Sketch | Tool::Fill);
        let wanted = drawing || !self.ed.selected.is_empty() || self.canvas.editing.is_some();
        let properties = wanted && self.dialog.is_none() && !zen && !self.view && !loose;
        if let Some(hint) = self.hint().filter(|_| self.dialog.is_none() && !self.prefs.hide_hints && !self.view) {
            // between the toolbar and the properties, in the middle of what a panel leaves
            let width = screen.width() - right - 2.0 * (left + 8.0).max(if properties { 220.0 } else { 8.0 });
            if width > 150.0 {
                area("hint", Align2::CENTER_TOP, -right / 2.0, TOP + 12.0).interactable(false).show(ctx, |ui| hint.show(ui, width));
            }
        }
        let bar = area("view", Align2::LEFT_BOTTOM, left + 12.0, -12.0).show(ctx, |ui| self.view_bar(ui));
        if self.shows_minimap() {
            let up = bar.response.rect.height() + 24.0;
            area("minimap", Align2::LEFT_BOTTOM, left + 12.0, -up).show(ctx, |ui| self.show_minimap(ui));
        }
        if zen {
            area("exit zen", Align2::RIGHT_BOTTOM, -12.0, -12.0).show(ctx, |ui| {
                let b = egui::Button::new(RichText::new(t("buttons.exitZenMode", "Exit zen mode")).size(12.0));
                if ui.add(b.min_size(vec2(0.0, 30.0))).clicked() {
                    self.act(ctx, Action::Zen);
                }
            });
        }

        if properties {
            let height = (screen.height() - TOP - 52.0).max(120.0);
            area("properties", Align2::RIGHT_TOP, -12.0 - right, TOP + 12.0).show(ctx, |ui| {
                island(ui).inner_margin(12).show(ui, |ui| {
                    ui.set_width(188.0);
                    egui::ScrollArea::vertical().max_height(height).min_scrolled_height(height).show(ui, |ui| {
                        ui.set_width(180.0);
                        self.properties(ui);
                    });
                });
            });
        }
        self.show_toast(ctx);
        self.show_dialog(ctx);
    }

    fn shown_tools(&self) -> Vec<&'static ToolInfo> {
        static ALL: [ToolInfo; TOOLS.len()] = TOOLS;
        ALL.iter().filter(|t| !self.prefs.hidden_tools.contains(&t.tool)).collect()
    }

    /// The rows and columns the ticked tools and the lock take.
    fn toolbar_size(&self, height: f32) -> (usize, usize) {
        let n = self.shown_tools().len() + 1;
        let rows = (((height - 6.0) / 34.0) as usize).clamp(1, n);
        (rows, n.div_ceil(rows))
    }

    /// The ticked tools, in as many columns as the height asks for.
    fn toolbar(&mut self, ui: &mut Ui, rows: usize, columns: usize) {
        let tools = self.shown_tools();
        ui.spacing_mut().item_spacing = vec2(2.0, 2.0);
        ui.horizontal_top(|ui| {
            // the first one is the lock
            for column in 0..columns {
                ui.vertical(|ui| {
                    for i in (column * rows..(column + 1) * rows).take_while(|i| *i <= tools.len()) {
                        if i == 0 {
                            let lock = if self.keep_tool { icons::LOCK } else { icons::UNLOCK };
                            let label = with_keys(t("toolBar.lock", "Keep selected tool active after drawing"), &self.keys(Action::KeepTool));
                            if icon_button(ui, lock, &label, self.keep_tool, true, 32.0, "").clicked() {
                                self.keep_tool = !self.keep_tool;
                            }
                            continue;
                        }
                        let info = tools[i - 1];
                        let keys = self.keys(Action::Tool(info.tool));
                        let corner = if keys.chars().count() == 1 { &keys } else { "" };
                        let label = with_keys(info.name(), &keys);
                        let on = self.tool == info.tool
                            || info.tool == Tool::Diagram && matches!(self.dialog, Some(Dialog::Describe));
                        if icon_button(ui, info.icon, &label, on, true, 32.0, corner).clicked() {
                            // the selection tool again is the lasso
                            let lasso = info.tool == Tool::Select && self.tool == Tool::Select;
                            self.set_tool(if lasso { Tool::Lasso } else { info.tool });
                        }
                    }
                });
            }
        });
    }

    /// The shortcut the user has for something. Empty if there's none.
    pub fn keys(&self, action: Action) -> String {
        self.prefs.keys.label(action)
    }

    /// What can be done with the tool or the selection at hand.
    fn hint(&self) -> Option<Hint> {
        use crate::canvas::Gesture;
        let one = |key: &str, en: &'static str, k: &str| Some(Hint::new(plain(key, en), &[("shortcut", k)]));
        let none = |key: &str, en: &'static str| Some(Hint::new(plain(key, en), &[]));
        let two = |key: &str, en: &'static str, a: &str, b: &str| Some(Hint::new(plain(key, en), &[("shortcut_1", a), ("shortcut_2", b)]));
        if self.canvas.editing.is_some() {
            return two("hints.text_editing", "Press {{shortcut_1}} or {{shortcut_2}} to finish editing", "Escape", "Ctrl + Enter");
        }
        if self.line_editing().is_some() && !self.canvas.busy() {
            return two(
                "hints.lineEditor_nothingSelected",
                "Select a point to edit (hold {{shortcut_1}} to select multiple),\nor hold {{shortcut_2}} and click to add new points",
                "Shift",
                "Alt",
            );
        }
        let drawing = match &self.canvas.gesture {
            Gesture::Points { .. } => {
                let en = "Click on last point or press {{shortcut_1}} or {{shortcut_2}} to finish";
                return two("hints.linearElementMulti", en, "Escape", "Enter");
            }
            Gesture::Create { id, .. } | Gesture::Point { id, .. } => self.ed.get(id),
            Gesture::Resize { .. } => {
                let en = "You can constrain proportions by holding {{shortcut_1}} while resizing,\nhold {{shortcut_2}} to resize from the center";
                return two("hints.resize", en, "Shift", "Alt");
            }
            Gesture::Rotate { .. } => {
                return one("hints.rotate", "You can constrain angles by holding {{shortcut}} while rotating", "Shift");
            }
            _ => None,
        };
        if drawing.is_some_and(|e| e.kind == Kind::Arrow) {
            let en = "Hold {{shortcut_1}} to disable binding, or {{shortcut_2}} to bind at a fixed point";
            return two("hints.arrowBindModifiers", en, "Ctrl", "Alt");
        }
        let edit_text = || one("hints.text_selected", "Double-click or press {{shortcut}} to edit text", "Enter");
        let edit_points = || one("hints.lineEditor_line_info", "Double-click or press {{shortcut}} to edit points", "Enter");
        match self.tool {
            Tool::Arrow if self.keys(Action::Tool(Tool::Arrow)).is_empty() => {
                none("hints.linearElement", "Click to start multiple points, drag for single line")
            }
            Tool::Arrow => {
                let en = "Click to start multiple points, drag for single line. Press {{shortcut}} again to change arrow type.";
                one("hints.arrowTool", en, &self.keys(Action::Tool(Tool::Arrow)))
            }
            Tool::Line => none("hints.linearElement", "Click to start multiple points, drag for single line"),
            Tool::Draw => none("hints.freeDraw", "Click and drag, release when you're finished"),
            Tool::Text => none("hints.text", "Tip: you can also add text by double-clicking anywhere with the selection tool"),
            Tool::Note => none("hints.stickynote", "Click to place a note, or drag to size it"),
            Tool::Embed => none("hints.embeddable", "Click-drag to create a website embed"),
            Tool::Sketch => none("hints.autoshape", "Draw rectangles, circles, diamonds, lines and arrows"),
            Tool::Fill if self.keys(Action::Tool(Tool::Fill)).is_empty() => None,
            Tool::Fill => one("app.fill_hint", "Click in an enclosed area to fill it. Press {shortcut} again to change the colour.", &self.keys(Action::Tool(Tool::Fill))),
            Tool::Lasso => none("app.lasso_hint", "Draw around the elements to select"),
            Tool::Select if self.ed.elements().is_empty() => None,
            Tool::Select => match &self.ed.selection()[..] {
                [] => {
                    let en = "To move canvas, hold {{shortcut_1}} or {{shortcut_2}} while dragging, or use the hand tool";
                    two("hints.canvasPanning", en, plain("keys.mmb", "Scroll wheel"), plain("keys.spacebar", "Space"))
                }
                [e] if e.is_text() => edit_text(),
                [e] if e.is_embed() => {
                    one("app.embed_hint", "Double-click to open the web page, press {shortcut} to change its address", "Enter")
                },
                [e] if e.kind == Kind::Line => edit_points(),
                [e] if e.kind == Kind::Arrow => None,
                [e] if e.bound_text_id().is_some() => edit_text(),
                [e] if e.can_hold_text() => one("hints.bindTextToElement", "{{shortcut}} to add text", "Enter"),
                _ => None,
            },
            _ => None,
        }
    }

    /// Gives how far the menus reach.
    fn menu_bar(&mut self, ui: &mut Ui) -> f32 {
        let ctx = ui.ctx().clone();
        // ticking tools leaves the menu open
        let open = egui::containers::menu::MenuConfig::new().close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
        let menus = egui::MenuBar::new().ui(ui, |ui| {
            let icon = self.icon.get_or_insert_with(|| {
                let size = (18.0 * ctx.pixels_per_point()).round() as u32;
                let p = icons::app_icon(size);
                let img = egui::ColorImage::from_rgba_premultiplied([size as usize; 2], p.data());
                ctx.load_texture("icon", img, egui::TextureOptions::LINEAR)
            });
            ui.add_space(4.0);
            ui.add(egui::Image::new(&*icon).fit_to_exact_size(vec2(18.0, 18.0)));
            ui.add_space(4.0);
            ui.menu_button(t("app.file", "File"), |ui| self.file_menu(ui, &ctx));
            ui.menu_button(t("buttons.edit", "Edit"), |ui| self.edit_menu(ui));
            egui::containers::menu::MenuButton::new(t("helpDialog.tools", "Tools")).config(open).ui(ui, |ui| self.tools_menu(ui));
            let help = ui.menu_button(t("helpDialog.title", "Help"), |ui| self.help_menu(ui)).response;
            if let Some(version) = self.updates.as_ref().and_then(|u| u.newer()) {
                let label = crate::lang::fill("app.update_to", "Update to {version}", &[("version", version)]);
                let label = RichText::new(label).color(accent(self.prefs.dark));
                let update = ui.button(label);
                if update.clicked() && self.dialog.is_none() {
                    self.open_preferences(&ctx, Page::Updates);
                }
                return update.rect.right();
            }
            help.rect.right()
        });
        menus.inner + 4.0
    }

    /// The free part of the menu bar moves the window, and has its buttons at the end.
    fn title_bar(&mut self, ui: &mut Ui, r: Rect) {
        const WIDTH: f32 = 46.0;
        let ctx = ui.ctx().clone();
        let maximized = ctx.input(|i| i.viewport().maximized == Some(true));
        ui.set_width(r.width());
        ui.set_height(r.height());
        let handle = r.with_max_x(r.right() - 3.0 * WIDTH);
        let handle = ui.interact(handle, ui.scope_id().with("handle"), Sense::click_and_drag());
        if handle.double_clicked() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
        } else if handle.drag_started_by(egui::PointerButton::Primary) {
            ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
            self.window_moves = true;
        }
        let middle = if maximized { t("app.restore", "Restore") } else { t("app.maximize", "Maximize") };
        let close = with_keys(t("buttons.close", "Close"), "Alt+F4");
        for (i, label) in [t("app.minimize", "Minimize"), middle, &close].into_iter().enumerate() {
            let at = Rect::from_min_size(egui::pos2(r.right() - (3 - i) as f32 * WIDTH, 0.0), vec2(WIDTH, BAR));
            let resp = ui.interact(at, ui.scope_id().with(i), Sense::click());
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
            let mut hovered = resp.hovered();
            if i == 1 {
                crate::window::place_maximize_button(at, ctx.pixels_per_point());
                hovered |= crate::window::maximize_hovered();
            }
            let mut color = ui.visuals().text_color();
            if hovered && i == 2 {
                ui.painter().rect_filled(at, 0.0, Color32::from_rgb(0xc4, 0x2b, 0x1c));
                color = Color32::WHITE;
            } else if hovered {
                ui.painter().rect_filled(at, 0.0, ui.visuals().widgets.inactive.bg_fill);
            }
            let line = Stroke::new(1.0, color);
            let c = at.center();
            let square = |x: f32, y: f32, size: f32| {
                let r = Rect::from_center_size(c + vec2(x, y), vec2(size, size));
                ui.painter().rect_stroke(r, 1.5, line, egui::StrokeKind::Middle);
            };
            match i {
                0 => {
                    ui.painter().hline(c.x - 5.0..=c.x + 5.0, c.y, line);
                }
                1 if maximized => {
                    square(-1.0, 1.0, 8.0);
                    let corner = [vec2(-2.0, -5.0), vec2(5.0, -5.0), vec2(5.0, 2.0)].map(|v| c + v);
                    ui.painter().line(corner.to_vec(), line);
                }
                1 => square(0.0, 0.0, 10.0),
                _ => {
                    ui.painter().line_segment([c - vec2(5.0, 5.0), c + vec2(5.0, 5.0)], line);
                    ui.painter().line_segment([c + vec2(-5.0, 5.0), c + vec2(5.0, -5.0)], line);
                }
            }
            if resp.clicked() {
                ctx.send_viewport_cmd(match i {
                    0 => egui::ViewportCommand::Minimized(true),
                    1 => egui::ViewportCommand::Maximized(!maximized),
                    _ => egui::ViewportCommand::Close,
                });
            }
        }
    }

    /// The open drawings.
    fn tab_strip(&mut self, ui: &mut Ui, r: Rect) {
        let ctx = ui.ctx().clone();
        let dark = ui.visuals().dark_mode;
        let behind = if dark { Color32::from_rgb(0x18, 0x18, 0x1c) } else { Color32::from_rgb(0xe9, 0xe9, 0xf1) };
        ui.set_width(r.width());
        ui.set_height(r.height());
        // or clicks would go to the canvas
        ui.interact(r, ui.scope_id().with("strip"), Sense::click_and_drag());
        ui.painter().rect_filled(r, 0.0, behind);
        let line = ui.visuals().window_stroke;
        ui.painter().hline(r.x_range(), r.bottom(), line);
        let (mut show, mut close) = (None, None);
        // to scroll to it when it has changed
        let known = ui.scope_id().with("known");
        let now = (self.front_tab(), self.tab_count());
        let moved = ctx.data(|d| d.get_temp(known)) != Some(now);
        ctx.data_mut(|d| d.insert_temp(known, now));
        let mut row = ui.new_child(egui::UiBuilder::new().max_rect(r).layout(egui::Layout::left_to_right(egui::Align::Center)));
        row.spacing_mut().item_spacing.x = 0.0;
        row.style_mut().always_scroll_the_only_direction = true;
        egui::ScrollArea::horizontal()
            .max_width(r.width() - 40.0)
            .auto_shrink([true, false])
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
            .show(&mut row, |ui| {
                for i in 0..self.tab_count() {
                    let on = i == self.front_tab();
                    let name = crate::lang::visual(&self.tab_name(i));
                    let star = if self.tab_is_dirty(i) { "*" } else { "" };
                    let v = ui.visuals();
                    let color = if on { v.text_color() } else { v.text_color().gamma_multiply(0.65) };
                    let font = egui::FontId::proportional(13.0);
                    let mut job = egui::text::LayoutJob::simple_singleline(format!("{name}{star}"), font, color);
                    job.wrap = egui::text::TextWrapping::truncate_at_width(180.0);
                    let text = ui.painter().layout_job(job);
                    let width = text.size().x + 42.0;
                    let (at, resp) = ui.allocate_exact_size(vec2(width, TABS), Sense::click());
                    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Tab, true, on, &name));
                    let cross = Rect::from_center_size(at.right_center() - vec2(17.0, 0.0), vec2(20.0, 20.0));
                    let x = ui.interact(cross, resp.id.with("close"), Sense::click());
                    let label = format!("{} {name}", t("buttons.close", "Close"));
                    x.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &label));
                    let on_x = x.hovered();
                    let v = ui.visuals();
                    if on {
                        ui.painter().rect_filled(at, 0.0, v.panel_fill);
                        ui.painter().hline(at.x_range(), at.top() + 1.0, Stroke::new(2.0, accent(dark)));
                    } else if resp.hovered() || on_x {
                        ui.painter().rect_filled(at, 0.0, v.panel_fill.gamma_multiply(0.5));
                    }
                    ui.painter().vline(at.right(), at.y_range(), line);
                    let middle = at.center().y - text.size().y / 2.0;
                    ui.painter().galley(egui::pos2(at.left() + 12.0, middle), text, color);
                    if on_x {
                        ui.painter().rect_filled(cross, 4.0, v.widgets.hovered.bg_fill);
                    }
                    icons::paint(ui.painter(), cross.shrink(3.0), icons::CLOSE, color, 1.2);
                    if on && moved {
                        resp.scroll_to_me(None);
                    }
                    if x.clicked() || resp.middle_clicked() {
                        close = Some(i);
                    } else if resp.clicked() {
                        show = Some(i);
                    }
                    if let Some(p) = self.tab_path(i) {
                        resp.on_hover_text(p.display().to_string());
                    }
                }
            });
        row.add_space(4.0);
        let label = with_keys(t("app.new", "New"), &self.keys(Action::New));
        if icon_button(&mut row, icons::PLUS, &label, false, true, 26.0, "").clicked() {
            self.new_tab();
        }
        if let Some(i) = close {
            self.close_tab(&ctx, i);
        } else if let Some(i) = show {
            self.show_tab(i);
        }
    }

    /// Makes the menu wide enough for these.
    fn top_width(&self, ui: &mut Ui, all: &[Action]) {
        let keys: Vec<_> = all.iter().map(|a| (a.name(), self.keys(*a))).collect();
        // the names start further to the left in the other menus
        ui.set_width(menu_width(ui, keys.iter().map(|(name, keys)| (*name, &**keys))).max(250.0) - 10.0);
    }

    fn file_menu(&mut self, ui: &mut Ui, ctx: &Context) {
        use Action::*;
        self.top_width(ui, &[New, Open, Save, SaveAs, Close, Export, Slides, Library, Present]);
        if top_item(ui, t("app.new", "New"), &self.keys(Action::New)) {
            self.new_tab();
        }
        if top_item(ui, t("buttons.load", "Open"), &self.keys(Action::Open)) {
            self.ask = Some(Ask::Open);
        }
        if !self.prefs.recent.is_empty() {
            let resp = top_row(ui, "", t("app.open_recent", "Open recent"), "", false);
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, t("app.open_recent", "Open recent")));
            let at = Rect::from_center_size(resp.rect.right_center() - vec2(14.0, 0.0), vec2(14.0, 14.0));
            icons::paint(ui.painter(), at, icons::CHEVRON, ui.visuals().text_color(), 1.3);
            egui::containers::menu::SubMenu::new().show(ui, &resp, |ui| {
                let names: Vec<String> = self.prefs.recent.iter().map(|p| crate::lang::visual(&file_name(p))).collect();
                ui.set_width(menu_width(ui, names.iter().map(|n| (&**n, ""))));
                for (p, name) in self.prefs.recent.clone().into_iter().zip(&names) {
                    if top_entry(ui, name, "").on_hover_text(p.display().to_string()).clicked() {
                        self.open_path(ctx, &p);
                    }
                }
            });
        }
        ui.separator();
        // the rest is for a drawing
        if self.at_home() {
            ui.disable();
        }
        if top_item(ui, t("buttons.save", "Save"), &self.keys(Action::Save)) {
            self.save(ctx);
        }
        if top_item(ui, t("buttons.saveAs", "Save as"), &self.keys(Action::SaveAs)) {
            self.ask = Some(Ask::SaveAs);
        }
        if top_item(ui, t("buttons.close", "Close"), &self.keys(Action::Close)) {
            self.close_tab(ctx, self.front_tab());
        }
        ui.separator();
        if top_item(ui, t("buttons.exportImage", "Export image..."), &self.keys(Action::Export)) {
            self.open_export();
        }
        ui.separator();
        ui.add_enabled_ui(!self.prefs.zen && !self.view, |ui| {
            if top_item(ui, Action::Slides.name(), &self.keys(Action::Slides)) {
                self.toggle_slides();
            }
            if top_item(ui, Action::Library.name(), &self.keys(Action::Library)) {
                self.toggle_library();
            }
        });
        if top_item(ui, Action::Present.name(), &self.keys(Action::Present)) {
            self.present();
        }
    }

    fn edit_menu(&mut self, ui: &mut Ui) {
        use Action::*;
        self.top_width(ui, &[Undo, Redo, Grid, Snap, Binding, Midpoints, Zen, View, Minimap, Preferences]);
        let changes = !self.view;
        ui.add_enabled_ui(self.ed.can_undo() && changes, |ui| {
            if top_item(ui, t("buttons.undo", "Undo"), &self.keys(Action::Undo)) {
                self.undo();
            }
        });
        ui.add_enabled_ui(self.ed.can_redo() && changes, |ui| {
            if top_item(ui, t("buttons.redo", "Redo"), &self.keys(Action::Redo)) {
                self.redo();
            }
        });
        ui.separator();
        ui.add_enabled_ui(!self.at_home(), |ui| {
            ui.add_enabled_ui(changes, |ui| {
                if top_item(ui, t("labels.clearCanvas", "Clear canvas"), "") {
                    self.dialog = Some(Dialog::ClearCanvas);
                }
            });
            for (_, a) in &SWITCHES {
                // it's what the tick is for
                let name = if *a == Action::Grid { t("labels.toggleGrid", "Show grid") } else { a.name() };
                ui.add_enabled_ui(changes || a.works_in_view_mode(), |ui| {
                    if switch_item(ui, name, &self.keys(*a), self.is_on(*a)) {
                        let ctx = ui.ctx().clone();
                        self.act(&ctx, *a);
                    }
                });
            }
        });
        ui.separator();
        if top_item(ui, t("labels.preferences", "Preferences"), &self.keys(Action::Preferences)) {
            self.open_preferences(ui.ctx(), Page::Appearance);
        }
    }

    fn help_menu(&mut self, ui: &mut Ui) {
        ui.set_width(240.0);
        let ctx = ui.ctx().clone();
        let newer = self.updates.as_ref().and_then(|u| u.newer()).map(str::to_string);
        let update = match &newer {
            Some(version) => crate::lang::fill("app.update_to", "Update to {version}", &[("version", version)]),
            None => t("app.update_look", "Check for updates").into(),
        };
        if top_item(ui, &update, "") {
            self.open_preferences(&ctx, Page::Updates);
            if let Some(u) = self.updates.as_mut().filter(|_| newer.is_none()) {
                u.look(&ctx, true);
            }
        }
        ui.separator();
        if top_item(ui, t("helpDialog.github", "Report an issue"), "") {
            self.open_page(ISSUES);
        }
        if top_item(ui, t("app.donate", "Donate"), "") {
            self.open_page(DONATE);
        }
    }

    /// Which tools the toolbar shows. The others keep their shortcuts.
    fn tools_menu(&mut self, ui: &mut Ui) {
        ui.set_width(250.0);
        ui.spacing_mut().item_spacing.y = 0.0;
        for info in &TOOLS {
            let shown = !self.prefs.hidden_tools.contains(&info.tool);
            if tool_item(ui, info.icon, info.name(), &self.keys(Action::Tool(info.tool)), shown) {
                if shown {
                    self.prefs.hidden_tools.push(info.tool);
                } else {
                    self.prefs.hidden_tools.retain(|t| *t != info.tool);
                }
                self.save_preferences();
            }
        }
    }

    fn view_bar(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            let zen = self.prefs.zen;
            let zoom = if zen { Frame::new().inner_margin(Margin::same(4)) } else { island(ui) };
            zoom.show(ui, |ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                let out = with_keys(t("buttons.zoomOut", "Zoom out"), &self.keys(Action::ZoomOut));
                if icon_button(ui, icons::MINUS, &out, false, true, 30.0, "").clicked() {
                    self.canvas.zoom_step(-1);
                }
                let zoom = format!("{:.0}%", self.canvas.zoom * 100.0);
                let b = egui::Button::new(RichText::new(zoom).size(12.0)).frame(false).min_size(vec2(44.0, 30.0));
                if ui.add(b).on_hover_text(with_keys(t("buttons.resetZoom", "Reset zoom"), &self.keys(Action::ResetZoom))).clicked() {
                    self.canvas.zoom_to(1.0);
                }
                let closer = with_keys(t("buttons.zoomIn", "Zoom in"), &self.keys(Action::ZoomIn));
                if icon_button(ui, icons::PLUS, &closer, false, true, 30.0, "").clicked() {
                    self.canvas.zoom_step(1);
                }
                let map = with_keys(Action::Minimap.name(), &self.keys(Action::Minimap));
                let shown = !zen && self.fits_minimap();
                if shown && icon_button(ui, icons::MAP, &map, self.prefs.minimap, true, 30.0, "").clicked() {
                    self.switch(|p| &mut p.minimap);
                }
            });
            if zen || self.view {
                return;
            }
            island(ui).show(ui, |ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                let undo = with_keys(t("buttons.undo", "Undo"), &self.keys(Action::Undo));
                if icon_button(ui, icons::UNDO, &undo, false, self.ed.can_undo(), 30.0, "").clicked() {
                    self.undo();
                }
                let redo = with_keys(t("buttons.redo", "Redo"), &self.keys(Action::Redo));
                if icon_button(ui, icons::REDO, &redo, false, self.ed.can_redo(), 30.0, "").clicked() {
                    self.redo();
                }
            });
            let buttons = island(ui).show(ui, |ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                let slides = with_keys(Action::Slides.name(), &self.keys(Action::Slides));
                if icon_button(ui, icons::SLIDES, &slides, self.slides.open, true, 30.0, "").clicked() {
                    self.toggle_slides();
                }
                let library = with_keys(Action::Library.name(), &self.keys(Action::Library));
                if icon_button(ui, icons::LIBRARY, &library, self.library.open, true, 30.0, "").clicked() {
                    self.toggle_library();
                }
            });
            self.side_buttons = buttons.response.rect;
        });
    }

    // ------------------------------------------------------------ properties

    /// The elements whose properties are shown: the selection with labels.
    fn subjects(&self) -> Vec<Arc<Element>> {
        match &self.canvas.editing {
            Some(t) => self.ed.elements_of(&self.edited(&t.id)),
            None => self.ed.elements_of(&self.ed.with_labels(&self.ed.selected)),
        }
    }

    /// The text being edited, together with the sticky note it's on.
    fn edited(&self, text: &str) -> Ids {
        let note = self.ed.get(text).and_then(|t| t.container_id.as_ref()).and_then(|c| self.ed.get(c));
        let note = note.filter(|c| c.kind == Kind::StickyNote).map(|c| c.id.clone());
        note.into_iter().chain([text.to_string()]).collect()
    }

    fn change(&mut self, f: impl Fn(&mut Element)) {
        match self.canvas.editing.as_ref().map(|t| self.edited(&t.id)) {
            Some(ids) => self.ed.restyle_these(ids, f),
            None => self.ed.restyle(f),
        }
    }

    fn properties(&mut self, ui: &mut Ui) {
        use Kind::*;
        let els = self.subjects();
        let creating = els.is_empty();
        let tool = match self.tool {
            // stands for all the shapes it can become
            Tool::Sketch => Some(Rectangle),
            // what it leaves is a line without a stroke
            Tool::Fill => Some(Line),
            t => t.kind(),
        };
        let paint = creating && self.tool == Tool::Fill;
        // does any element, or the one about to be drawn, have this property?
        let has = |f: &dyn Fn(&Kind) -> bool| {
            if creating { tool.as_ref().is_some_and(f) } else { els.iter().any(|e| f(&e.kind)) }
        };
        let strokes = !paint && has(&|k| !matches!(k, Image | Frame));
        let filled = has(&|k| matches!(k, Rectangle | Diamond | Ellipse | Line | Freedraw | Other(_)));
        let notes = has(&|k| *k == StickyNote);
        let outlined = !paint && has(&|k| matches!(k, Rectangle | Diamond | Ellipse | Line | Arrow | Other(_)));
        let widths = outlined || has(&|k| *k == Freedraw);
        let sketch = creating && self.tool == Tool::Sketch;
        let edges = !paint && !sketch && has(&|k| matches!(k, Rectangle | Diamond | Line | Image | StickyNote | Other(_)));
        let arrows = has(&|k| *k == Arrow);
        let texts = has(&|k| matches!(k, Text | StickyNote)) && (creating || els.iter().any(|e| e.is_text()));
        let pens = has(&|k| *k == Freedraw);

        let s = self.ed.style.clone();
        let first = |f: &dyn Fn(&Element) -> bool| els.iter().find(|e| f(e)).cloned();
        ui.spacing_mut().item_spacing = vec2(4.0, 6.0);

        if strokes {
            heading(ui, t("labels.stroke", "Stroke"));
            let new = if notes { &s.note_ink } else { &s.stroke };
            let now = first(&|e| e.kind != Image).map_or(new.clone(), |e| e.stroke_color.clone());
            if let Some(c) = color_row(ui, "stroke", &color::STROKE_PICKS, &now, self.prefs.dark) {
                // a sticky note's colours stay with sticky notes
                *if notes { &mut self.ed.style.note_ink } else { &mut self.ed.style.stroke } = c.clone();
                self.change(|e| {
                    if !matches!(e.kind, Image | Frame) {
                        e.stroke_color = c.clone()
                    }
                });
            }
        }
        if filled || notes {
            heading(ui, t("labels.background", "Background"));
            let shape = first(&|e| !e.is_text() && e.kind != Arrow);
            let new = if notes { s.note_background.clone() } else if paint { self.paint() } else { s.background.clone() };
            let now = shape.as_ref().map_or(new, |e| e.background_color.clone());
            let picks = match (notes && !filled, paint) {
                (true, _) => note::BACKGROUND_PICKS,
                (_, true) => PAINT_PICKS,
                _ => color::BACKGROUND_PICKS,
            };
            if let Some(c) = color_row(ui, "background", &picks, &now, self.prefs.dark) {
                *if notes && !filled { &mut self.ed.style.note_background } else { &mut self.ed.style.background } = c.clone();
                self.change(|e| {
                    if !matches!(e.kind, Text | Arrow | Image | Frame) {
                        e.background_color = c.clone()
                    }
                });
            }
            if filled && !color::is_transparent(&now) {
                heading(ui, t("labels.fill", "Fill"));
                let now = shape.map_or(s.fill_style, |e| e.fill_style.clone());
                let choice = choices(
                    ui,
                    &now.as_str(),
                    &[
                        ("hachure", icons::FILL_HACHURE, t("labels.hachure", "Hachure")),
                        ("cross-hatch", icons::FILL_CROSS, t("labels.crossHatch", "Cross-hatch")),
                        ("zigzag", icons::FILL_ZIGZAG, t("labels.zigzag", "Zigzag")),
                        ("solid", icons::FILL_SOLID, t("labels.solid", "Solid")),
                    ],
                );
                if let Some(v) = choice {
                    self.ed.style.fill_style = v.into();
                    self.change(|e| e.fill_style = v.into());
                }
            }
        }
        if widths {
            heading(ui, t("labels.strokeWidth", "Stroke width"));
            let now = first(&|e| !e.is_text())
                .map_or(s.width, |e| (0..3).find(|i| stroke_width(&e.kind, *i) == e.stroke_width).unwrap_or(9));
            ui.horizontal(|ui| {
                let names = [t("labels.thin", "Thin"), t("labels.bold", "Medium"), t("labels.extraBold", "Bold")];
                for (i, label) in names.iter().enumerate() {
                    let resp = icon_button(ui, "", label, now == i, true, 30.0, "");
                    let c = resp.rect.center();
                    let stroke = Stroke::new([1.2, 2.5, 4.5][i], ui.visuals().text_color());
                    ui.painter().line_segment([c - vec2(8.0, 0.0), c + vec2(8.0, 0.0)], stroke);
                    if resp.clicked() {
                        self.ed.style.width = i;
                        self.change(|e| {
                            if !matches!(e.kind, Text | Image | Frame) {
                                e.stroke_width = stroke_width(&e.kind, i)
                            }
                        });
                    }
                }
            });
        }
        if pens {
            let now = first(&|e| e.kind == Freedraw).map_or(s.pressure, |e| {
                e.stroke_options.as_ref().is_none_or(|o| o.variability != "constant")
            });
            let mut on = now;
            if ui.checkbox(&mut on, t("labels.pressure", "Vary width while drawing")).changed() {
                self.ed.style.pressure = on;
                self.change(|e| {
                    if e.kind == Freedraw {
                        let o = e.stroke_options.get_or_insert(crate::model::StrokeOptions {
                            variability: String::new(),
                            streamline: 0.5,
                        });
                        o.variability = if on { "variable" } else { "constant" }.into();
                    }
                });
            }
        }
        if outlined {
            heading(ui, t("labels.strokeStyle", "Stroke style"));
            let line = first(&|e| !e.is_text() && e.kind != Freedraw);
            let now = line.map_or(s.stroke_style.clone(), |e| e.stroke_style.clone());
            let choice = choices(
                ui,
                &now.as_str(),
                &[("solid", icons::LINE, t("labels.strokeStyle_solid", "Solid line")), ("dashed", icons::DASHED, t("labels.strokeStyle_dashed", "Dashed")), ("dotted", icons::DOTTED, t("labels.strokeStyle_dotted", "Dotted"))],
            );
            if let Some(v) = choice {
                self.ed.style.stroke_style = v.into();
                self.change(|e| e.stroke_style = v.into());
            }
        }
        if outlined || notes {
            heading(ui, t("labels.sloppiness", "Sloppiness"));
            let line = first(&|e| !e.is_text() && e.kind != Freedraw);
            let now = line.map_or(s.roughness, |e| e.roughness);
            let choice = choices(
                ui,
                &now,
                &[(0.0, icons::ROUGH_0, t("labels.architect", "Architect")), (1.0, icons::ROUGH_1, t("labels.artist", "Artist")), (2.0, icons::ROUGH_2, t("labels.cartoonist", "Cartoonist"))],
            );
            if let Some(v) = choice {
                self.ed.style.roughness = v;
                self.change(|e| e.roughness = v);
            }
        }
        if edges {
            heading(ui, t("labels.edges", "Edges"));
            let now = first(&|e| matches!(e.kind, Rectangle | Diamond | Line | Image | StickyNote | Other(_)))
                .map_or(s.round, |e| e.roundness.is_some());
            let choice = choices(
                ui,
                &now,
                &[(false, icons::EDGE_SHARP, t("labels.sharp", "Sharp edges")), (true, icons::EDGE_ROUND, t("labels.round", "Round edges"))],
            );
            if let Some(v) = choice {
                self.ed.style.round = v;
                self.change(|e| {
                    let kind = match e.kind {
                        Rectangle | Image | Other(_) => 3,
                        Diamond | Line | StickyNote => 2,
                        _ => return,
                    };
                    e.roundness = v.then_some(Roundness { kind, value: None });
                });
            }
        }
        if arrows {
            heading(ui, t("labels.arrowtypes", "Arrow type"));
            let arrow = first(&|e| e.kind == Arrow);
            let now = arrow.as_ref().map_or(s.arrow, |e| arrow_type(e));
            let choice = choices(
                ui,
                &now,
                &[
                    (ArrowType::Sharp, icons::ARROW_SHARP, t("labels.arrowtype_sharp", "Sharp arrow")),
                    (ArrowType::Round, icons::ARROW_ROUND, t("labels.arrowtype_round", "Curved arrow")),
                    (ArrowType::Elbow, icons::ARROW_ELBOW, t("labels.arrowtype_elbowed", "Elbow arrow")),
                ],
            );
            if let Some(v) = choice {
                self.set_arrows(v);
            }
            heading(ui, t("labels.arrowheads", "Arrowheads"));
            for start in [true, false] {
                let now = match &arrow {
                    Some(e) if start => e.start_arrowhead.clone(),
                    Some(e) => e.end_arrowhead.clone(),
                    None if start => s.start_head.clone(),
                    None => s.end_head.clone(),
                };
                let now = now.unwrap_or_default();
                let shown = HEADS.iter().find(|h| h.0 == now).map_or(now.as_str(), |h| t(h.1, h.2));
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::hover());
                    let side = if start { icons::ARROW_BACK } else { icons::ARROW };
                    icons::paint(ui.painter(), r.shrink(1.0), side, ui.visuals().text_color(), 1.3);
                    egui::ComboBox::from_id_salt(("head", start)).selected_text(shown).width(146.0).show_ui(ui, |ui| {
                        for (id, key, en) in HEADS {
                            if ui.selectable_label(id == now, t(key, en)).clicked() {
                                let v = (!id.is_empty()).then(|| id.to_string());
                                if start {
                                    self.ed.style.start_head = v.clone();
                                } else {
                                    self.ed.style.end_head = v.clone();
                                }
                                self.change(|e| {
                                    if e.kind == Arrow {
                                        *if start { &mut e.start_arrowhead } else { &mut e.end_arrowhead } = v.clone();
                                    }
                                });
                            }
                        }
                    });
                });
            }
        }
        if texts {
            self.text_properties(ui, first(&|e| e.is_text()));
        }

        if !sketch {
            heading(ui, t("labels.opacity", "Opacity"));
            let mut opacity = els.first().map_or(s.opacity, |e| e.opacity);
            ui.spacing_mut().slider_width = 130.0;
            if ui.add(egui::Slider::new(&mut opacity, 0.0..=100.0).step_by(10.0)).changed() {
                self.ed.style.opacity = opacity;
                self.change(|e| e.opacity = opacity);
            }
        }
        if !self.ed.selected.is_empty() {
            self.arrange(ui);
        }
    }

    fn text_properties(&mut self, ui: &mut Ui, now: Option<Arc<Element>>) {
        let s = self.ed.style.clone();
        heading(ui, t("labels.fontFamily", "Font"));
        let font = now.as_ref().map_or(s.font, |e| e.font());
        let shown = text::FONTS.iter().find(|f| f.0 == font).map_or(t("app.other", "Other"), |f| f.1);
        egui::ComboBox::from_id_salt("font").selected_text(shown).width(170.0).show_ui(ui, |ui| {
            for (id, name) in text::FONTS {
                let label = RichText::new(name).family(font_family(id)).size(15.0);
                if ui.selectable_label(id == font, label).clicked() {
                    self.ed.style.font = id;
                    self.change(|e| {
                        if e.is_text() {
                            e.font_family = Some(json!(id));
                            e.line_height = Some(text::default_line_height(id));
                        }
                    });
                }
            }
        });
        heading(ui, t("labels.fontSize", "Font size"));
        let mut size = now.as_ref().map_or(s.font_size, |e| e.base_size());
        ui.horizontal(|ui| {
            let mut picked = None;
            for (label, v) in [("S", 16.0), ("M", 20.0), ("L", 28.0), ("XL", 36.0)] {
                let b = egui::Button::new(label).selected((size - v).abs() < 0.01).min_size(vec2(26.0, 26.0));
                if ui.add(b).clicked() {
                    picked = Some(v);
                }
            }
            if ui.add(egui::DragValue::new(&mut size).range(1.0..=999.0).speed(0.5).max_decimals(1)).changed() {
                picked = Some(size);
            }
            if let Some(v) = picked {
                self.ed.style.font_size = v;
                self.change(|e| {
                    if e.is_text() {
                        e.set_font_size(v)
                    }
                });
            }
        });
        heading(ui, t("labels.textAlign", "Text align"));
        let align = now.as_ref().and_then(|e| e.text_align.clone()).unwrap_or(s.align);
        let choice = choices(
            ui,
            &align.as_str(),
            &[("left", icons::LEFT, t("labels.left", "Align text left")), ("center", icons::CENTER, t("labels.center", "Centre text")), ("right", icons::RIGHT, t("labels.right", "Align text right"))],
        );
        if let Some(v) = choice {
            self.ed.style.align = v.into();
            self.change(|e| {
                if e.is_text() {
                    e.text_align = Some(v.into())
                }
            });
        }
        if now.is_some_and(|e| e.container_id.is_some()) {
            let now = self.subjects().iter().find_map(|e| e.vertical_align.clone()).unwrap_or_default();
            let choice = choices(
                ui,
                &now.as_str(),
                &[("top", icons::ALIGN_TOP, t("labels.alignTop", "Text at the top")), ("middle", icons::ALIGN_CENTER_Y, t("labels.centerVertically", "Text in the middle")), ("bottom", icons::ALIGN_BOTTOM, t("labels.alignBottom", "Text at the bottom"))],
            );
            if let Some(v) = choice {
                self.change(|e| {
                    if e.is_text() {
                        e.vertical_align = Some(v.into())
                    }
                });
            }
        }
    }

    fn arrange(&mut self, ui: &mut Ui) {
        heading(ui, t("labels.layers", "Layers"));
        let order = actions(
            ui,
            &[
                (Order::Back, icons::TO_BACK, with_keys(t("labels.sendToBack", "Send to back"), &self.keys(Action::Order(Order::Back)))),
                (Order::Backward, icons::BACKWARD, with_keys(t("labels.sendBackward", "Send backward"), &self.keys(Action::Order(Order::Backward)))),
                (Order::Forward, icons::FORWARD, with_keys(t("labels.bringForward", "Bring forward"), &self.keys(Action::Order(Order::Forward)))),
                (Order::Front, icons::TO_FRONT, with_keys(t("labels.bringToFront", "Bring to front"), &self.keys(Action::Order(Order::Front)))),
            ],
        );
        if let Some(o) = order {
            self.ed.reorder(o);
        }
        let several = self.ed.selected.len() > 1;
        if several {
            heading(ui, t("labels.align", "Align"));
            let a = actions(
                ui,
                &[
                    (Align::Left, icons::ALIGN_LEFT, t("labels.alignLeft", "Align left")),
                    (Align::CenterX, icons::ALIGN_CENTER_X, t("labels.centerHorizontally", "Center horizontally")),
                    (Align::Right, icons::ALIGN_RIGHT, t("labels.alignRight", "Align right")),
                ],
            )
            .or(actions(
                ui,
                &[
                    (Align::Top, icons::ALIGN_TOP, t("labels.alignTop", "Align top")),
                    (Align::CenterY, icons::ALIGN_CENTER_Y, t("labels.centerVertically", "Center vertically")),
                    (Align::Bottom, icons::ALIGN_BOTTOM, t("labels.alignBottom", "Align bottom")),
                ],
            ));
            if let Some(a) = a {
                self.ed.align(a);
            }
            if self.ed.selected.len() > 2 {
                let d = actions(
                    ui,
                    &[(true, icons::DISTRIBUTE_X, t("labels.distributeHorizontally", "Distribute horizontally")), (false, icons::DISTRIBUTE_Y, t("labels.distributeVertically", "Distribute vertically"))],
                );
                if let Some(h) = d {
                    self.ed.distribute(h);
                }
            }
        }
        heading(ui, t("labels.actions", "Actions"));
        let mut list = vec![(0, icons::DUPLICATE, with_keys(t("labels.duplicateSelection", "Duplicate"), &self.keys(Action::Duplicate))), (1, icons::DELETE, with_keys(t("labels.delete", "Delete"), "Del"))];
        if several {
            list.push((2, icons::GROUP, with_keys(t("labels.group", "Group"), &self.keys(Action::Group))));
        }
        if self.ed.selection().iter().any(|e| !e.group_ids.is_empty()) {
            list.push((3, icons::UNGROUP, with_keys(t("labels.ungroup", "Ungroup"), &self.keys(Action::Ungroup))));
        }
        match actions(ui, &list) {
            Some(0) => self.ed.duplicate([10.0, 10.0]),
            Some(1) => self.ed.delete_selected(),
            Some(2) => self.ed.group_selected(),
            Some(3) => self.ed.ungroup(),
            _ => {}
        }
    }

    pub fn context_menu(&mut self, ui: &mut Ui) {
        if self.ed.selected.is_empty() {
            return self.canvas_menu(ui);
        }
        let entries = self.selection_entries();
        if let Some(what) = self.show_entries(ui, &entries) {
            let ctx = ui.ctx().clone();
            self.choose(&ctx, what);
        }
    }

    /// What can be done with the selection, in groups that a line goes between.
    fn selection_entries(&self) -> Vec<Vec<Entry>> {
        let ed = &self.ed;
        let selection = ed.selection();
        let one = if let [e] = &selection[..] { Some(e) } else { None };
        let act = |icon, a: Action| Entry::new(icon, a.name(), self.keys(a), Do::Act(a));
        let entry = |icon, label, what| Entry::new(icon, label, String::new(), what);
        let copy = Entry::new(icons::COPY, t("labels.copy", "Copy"), "Ctrl+C".into(), Do::Copy);
        let mut pictures = vec![act(icons::PNG, Action::CopyPng), act(icons::SVG, Action::CopySvg)];
        if self.selected_text().is_some() {
            pictures.push(entry(icons::COPY, t("labels.copyText", "Copy to clipboard as text"), Do::CopyText));
        }
        if self.view {
            return vec![vec![copy], pictures];
        }
        let edit = vec![
            Entry::new(icons::CUT, t("labels.cut", "Cut"), "Ctrl+X".into(), Do::Cut),
            copy,
            Entry::new(icons::PASTE, t("labels.paste", "Paste"), "Ctrl+V".into(), Do::Paste),
        ];
        let mut frames = vec![];
        if one.is_some_and(|e| e.kind == Kind::Frame) {
            frames.push(entry(icons::FRAME, t("labels.selectAllElementsInFrame", "Select all elements in frame"), Do::SelectInside));
            frames.push(entry(icons::FRAME, t("labels.removeAllElementsFromFrame", "Remove all elements from frame"), Do::EmptyFrame));
        }
        if !selection.iter().any(|e| e.kind == Kind::Frame) {
            frames.push(match ed.frame_to_remove() {
                Some(_) => entry(icons::FRAME, t("labels.removeFrame", "Remove frame"), Do::RemoveFrame),
                None => entry(icons::FRAME, t("labels.wrapSelectionInFrame", "Wrap selection in frame"), Do::WrapInFrame),
            });
        }
        let styles = vec![act(icons::PAINT, Action::CopyStyle), act(icons::PAINT, Action::PasteStyle)];
        let mut together = vec![];
        if ed.can_group() {
            together.push(act(icons::GROUP, Action::Group));
        }
        if one.is_some_and(|e| e.is_text() && e.container_id.is_none() && e.auto_resize == Some(false)) {
            together.push(entry(icons::AUTO_SIZE, t("labels.autoResize", "Enable text auto-resizing"), Do::AutoSize));
        }
        if !ed.labelled().is_empty() {
            together.push(entry(icons::UNBIND, t("labels.unbindText", "Unbind text"), Do::UnbindText));
        }
        if ed.text_and_shape().is_some() {
            together.push(entry(icons::IN_CONTAINER, t("labels.bindText", "Bind text to the container"), Do::BindText));
        }
        if !ed.free_texts().is_empty() {
            let label = t("labels.createContainerFromText", "Wrap text in a container");
            together.push(entry(icons::IN_CONTAINER, label, Do::WrapText));
        }
        if selection.iter().any(|e| !e.group_ids.is_empty()) {
            together.push(act(icons::UNGROUP, Action::Ungroup));
        }
        let mut line = vec![];
        if let Some(e) = one.filter(|e| e.is_linear() && !e.is_elbow() && self.line_editing().is_none()) {
            let arrow = e.kind == Kind::Arrow;
            let label = if arrow { t("labels.lineEditor.editArrow", "Edit arrow") } else { t("labels.lineEditor.edit", "Edit line") };
            line.push(entry(icons::EDIT_LINE, label, Do::EditLine));
        }
        let mut link = vec![];
        if selection.iter().any(|e| e.link.as_deref().is_some_and(is_web)) {
            link.push(entry(icons::LINK, t("labels.link.label", "Open link"), Do::OpenLink));
        }
        if one.is_some_and(|e| e.is_embed()) {
            link.push(Entry::new(icons::LINK, t("labels.link.editEmbed", "Edit web address…"), "Enter".into(), Do::Address));
        }
        let lock = if selection.iter().any(|e| e.locked) {
            entry(icons::UNLOCK, t("labels.elementLock.unlock", "Unlock"), Do::Unlock)
        } else {
            let keys = self.keys(Action::Lock);
            Entry::new(icons::LOCK, t("labels.elementLock.lock", "Lock"), keys, Do::Act(Action::Lock))
        };
        vec![
            edit,
            frames,
            pictures,
            styles,
            together,
            vec![entry(icons::LIBRARY, t("labels.addToLibrary", "Add to library"), Do::AddToLibrary)],
            vec![entry(icons::ARRANGE, t("labels.arrange", "Arrange"), Do::Arrange)],
            line,
            link,
            vec![act(icons::COPY_PLUS, Action::Duplicate), lock],
            vec![Entry::new(icons::DELETE, t("labels.delete", "Delete"), "Del".into(), Do::Delete)],
        ]
    }

    /// The entries of the menu that opens beside "Arrange".
    fn arrange_entries(&self) -> Vec<Vec<Entry>> {
        let act = |icon, a: Action| Entry::new(icon, a.name(), self.keys(a), Do::Act(a));
        let entry = |icon, label, what| Entry::new(icon, label, String::new(), what);
        let mut all = vec![vec![
            act(icons::BACKWARD, Action::Order(Order::Backward)),
            act(icons::FORWARD, Action::Order(Order::Forward)),
            act(icons::TO_BACK, Action::Order(Order::Back)),
            act(icons::TO_FRONT, Action::Order(Order::Front)),
        ]];
        if self.ed.can_align() {
            all.push(vec![
                act(icons::ALIGN_LEFT, Action::Align(Align::Left)),
                entry(icons::ALIGN_CENTER_X, t("labels.centerHorizontally", "Center horizontally"), Do::Align(Align::CenterX)),
                act(icons::ALIGN_RIGHT, Action::Align(Align::Right)),
            ]);
            all.push(vec![
                act(icons::ALIGN_TOP, Action::Align(Align::Top)),
                entry(icons::ALIGN_CENTER_Y, t("labels.centerVertically", "Center vertically"), Do::Align(Align::CenterY)),
                act(icons::ALIGN_BOTTOM, Action::Align(Align::Bottom)),
            ]);
        }
        if self.ed.can_distribute() {
            all.push(vec![
                entry(icons::DISTRIBUTE_X, t("labels.distributeHorizontally", "Distribute horizontally"), Do::Distribute(true)),
                entry(icons::DISTRIBUTE_Y, t("labels.distributeVertically", "Distribute vertically"), Do::Distribute(false)),
            ]);
        }
        all.push(vec![act(icons::FLIP_X, Action::FlipX), act(icons::FLIP_Y, Action::FlipY)]);
        all
    }

    fn show_entries(&self, ui: &mut Ui, groups: &[Vec<Entry>]) -> Option<Do> {
        ui.set_width(menu_width(ui, groups.iter().flatten().map(|e| (&e.label[..], &e.keys[..]))));
        ui.spacing_mut().item_spacing.y = 1.0;
        // in a low window it scrolls, below the title bar
        let height = ui.ctx().content_rect().height() - 56.0;
        ui.set_max_height(height);
        egui::ScrollArea::vertical().max_height(height).show(ui, |ui| self.entry_rows(ui, groups)).inner
    }

    fn entry_rows(&self, ui: &mut Ui, groups: &[Vec<Entry>]) -> Option<Do> {
        let mut chosen = None;
        for (n, group) in groups.iter().filter(|g| !g.is_empty()).enumerate() {
            if n > 0 {
                ui.separator();
            }
            for e in group {
                if e.what == Do::Arrange {
                    let inner = sub_menu(ui, e.icon, &e.label, |ui| {
                        self.show_entries(ui, &self.arrange_entries())
                    });
                    chosen = chosen.or(inner.flatten());
                    continue;
                }
                let red = if ui.visuals().dark_mode { BAD_IN_DARK } else { BAD };
                if icon_row(ui, e.icon, &e.label, &e.keys, None, (e.what == Do::Delete).then_some(red)) {
                    chosen = Some(e.what);
                }
            }
        }
        chosen
    }

    fn choose(&mut self, ctx: &Context, what: Do) {
        let selection = self.ed.selection();
        let Some(first) = selection.first() else { return };
        match what {
            Do::Act(a) => self.act(ctx, a),
            Do::Cut => self.cut(ctx),
            Do::Copy => self.copy(ctx),
            Do::Paste => self.paste_from_clipboard(ctx),
            Do::CopyText => {
                if let Some(s) = self.selected_text() {
                    ctx.copy_text(s);
                }
            }
            Do::WrapInFrame => self.ed.wrap_in_frame(),
            Do::RemoveFrame => self.ed.remove_frame(),
            Do::SelectInside => self.ed.select_inside(&first.id),
            Do::EmptyFrame => self.ed.empty_frame(&first.id),
            Do::AutoSize => self.ed.auto_size(&first.id),
            Do::UnbindText => self.ed.unbind_texts(),
            Do::BindText => self.ed.bind_text(),
            Do::WrapText => self.ed.wrap_texts(),
            Do::AddToLibrary => self.add_to_library(ctx),
            Do::Arrange => {}
            Do::Align(a) => self.ed.align(a),
            Do::Distribute(across) => self.ed.distribute(across),
            Do::EditLine => self.edit_line(&first.id),
            Do::OpenLink => {
                if let Some(e) = selection.iter().find(|e| e.link.as_deref().is_some_and(is_web)) {
                    self.open_embed(e);
                }
            }
            Do::Address => self.ask_address(first),
            Do::Unlock => {
                let ids = self.ed.selected.clone();
                self.ed.set_locked(&ids, false);
            }
            Do::Delete => self.ed.delete_selected(),
        }
    }

    /// The selected texts, those in shapes too.
    fn selected_text(&self) -> Option<String> {
        let all = self.ed.elements_of(&self.ed.with_labels(&self.ed.selected));
        let texts: Vec<&str> = all.iter().filter(|e| e.is_text()).map(|e| e.shown_text()).collect();
        (!texts.is_empty()).then(|| texts.join("\n\n"))
    }

    /// The menu of the canvas itself.
    fn canvas_menu(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let shown = [Action::CopyPng, Action::CopySvg].into_iter().chain(SWITCHES.map(|s| s.1));
        let shown: Vec<_> = shown.map(|a| (a.name(), self.keys(a))).collect();
        ui.set_width(menu_width(ui, shown.iter().map(|(n, k)| (*n, &k[..]))));
        ui.spacing_mut().item_spacing.y = 1.0;
        if !self.view {
            if icon_item(ui, icons::PASTE, t("labels.paste", "Paste"), "Ctrl+V", None) {
                self.paste_from_clipboard(&ctx);
            }
            ui.separator();
        }
        ui.add_enabled_ui(!self.ed.elements().is_empty(), |ui| {
            for (icon, a) in [(icons::PNG, Action::CopyPng), (icons::SVG, Action::CopySvg)] {
                if icon_item(ui, icon, a.name(), &self.keys(a), None) {
                    self.act(&ctx, a);
                }
            }
        });
        ui.separator();
        if !self.view {
            let all = Action::SelectAll;
            if icon_item(ui, icons::SELECT_ALL, all.name(), &self.keys(all), None) {
                self.act(&ctx, all);
            }
            if let Some(id) = self.locked_at_pointer()
                && icon_item(ui, icons::UNLOCK, t("labels.elementLock.unlock", "Unlock"), "", None)
            {
                self.ed.set_locked(&[id].into(), false);
            }
            if self.ed.elements().iter().any(|e| e.locked)
                && icon_item(ui, icons::UNLOCK, t("labels.elementLock.unlockAll", "Unlock everything"), "", None)
            {
                let ids = self.ed.elements().iter().filter(|e| e.locked).map(|e| e.id.clone()).collect();
                self.ed.set_locked(&ids, false);
            }
            ui.separator();
        }
        let view = self.view;
        for (icon, a) in SWITCHES.into_iter().filter(|(_, a)| !view || a.works_in_view_mode()) {
            let name = if a == Action::Grid { t("labels.toggleGrid", "Toggle grid") } else { a.name() };
            if icon_item(ui, icon, name, &self.keys(a), Some(self.is_on(a))) {
                self.act(&ctx, a);
            }
        }
    }

    // --------------------------------------------------------------- dialogs

    fn show_toast(&mut self, ctx: &Context) {
        let Some((message, until)) = &self.toast else { return };
        let left = until - ctx.input(|i| i.time);
        if left <= 0.0 {
            self.toast = None;
            return;
        }
        egui::Area::new(egui::Id::unique("toast"))
            .anchor(Align2::CENTER_BOTTOM, vec2(0.0, -24.0))
            .order(egui::Order::Tooltip)
            .interactable(false)
            .show(ctx, |ui| {
                island(ui).inner_margin(10).show(ui, |ui| ui.add(egui::Label::new(message).extend()));
            });
        ctx.request_repaint_after(std::time::Duration::from_secs_f64(left));
    }

    fn show_dialog(&mut self, ctx: &Context) {
        let Some(mut dialog) = self.dialog.take() else { return };
        let mut keep = true;
        let mut cancelled = false;
        let modal = egui::Modal::new(egui::Id::unique("dialog"));
        let frame = Frame::window(&ctx.global_style()).inner_margin(20);
        let modal = modal.frame(frame).show(ctx, |ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
            match &mut dialog {
                Dialog::Unsaved(next) => {
                    ui.set_width(340.0);
                    ui.heading(t("app.save_title", "Save your changes?"));
                    let name = self.document_name();
                    wrapped(ui, &fill_plain("app.unsaved", "“{name}” has changes that aren't saved.", &[("name", &name)]), |t| t);
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if ui.button(t("buttons.save", "Save")).clicked() {
                            keep = false;
                            self.save_then(ctx, *next);
                        }
                        if ui.button(t("app.dont_save", "Don't save")).clicked() {
                            keep = false;
                            self.proceed(ctx, *next);
                        }
                        if ui.button(t("buttons.cancel", "Cancel")).clicked() {
                            keep = false;
                        }
                    });
                }
                Dialog::ClearCanvas => {
                    ui.set_width(320.0);
                    ui.heading(t("clearCanvasDialog.title", "Clear canvas"));
                    paragraph(ui, "alerts.clearReset", "This will clear the whole canvas. You can undo it.");
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if ui.button(t("buttons.clear", "Clear")).clicked() {
                            keep = false;
                            let all = self.ed.elements().iter().map(|e| e.id.clone()).collect();
                            self.ed.delete(&all);
                        }
                        if ui.button(t("buttons.cancel", "Cancel")).clicked() {
                            keep = false;
                        }
                    });
                }
                Dialog::RemoveItems(_) | Dialog::ResetLibrary => {
                    ui.set_width(320.0);
                    ui.heading(Action::Library.name());
                    let text = match &dialog {
                        Dialog::RemoveItems(ids) => {
                            let count = ids.len().to_string();
                            fill_plain("alerts.removeItemsFromsLibrary", "Delete {{count}} item(s) from library?", &[("count", &count)])
                        }
                        _ => plain("alerts.resetLibrary", "This will clear your library. Are you sure?").into(),
                    };
                    wrapped(ui, &text, |t| t);
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if ui.button(t("labels.delete", "Delete")).clicked() {
                            keep = false;
                            match &dialog {
                                Dialog::RemoveItems(ids) => self.remove_items(ctx, ids),
                                _ => self.reset_library(ctx),
                            }
                        }
                        if ui.button(t("buttons.cancel", "Cancel")).clicked() {
                            keep = false;
                        }
                    });
                }
                Dialog::CantSave { ask, path, reason, blocked, under } => {
                    ui.set_width(480.0);
                    if *blocked {
                        ui.heading(t("app.blocked", "Windows stopped the app from saving"));
                        let folder = path.parent().map(crate::app::file_name).unwrap_or_default();
                        let en = "To protect your files from ransomware, Windows only lets apps it knows save in “{folder}”.";
                        wrapped(ui, &fill_plain("app.blocked_why", en, &[("folder", &folder)]), |t| t);
                        ui.add_space(2.0);
                        let program = std::env::current_exe().map(|p| crate::app::file_name(&p)).unwrap_or_default();
                        let en = "To allow this app, open the Windows setting and add {program} from the apps blocked recently. Then try again.";
                        wrapped(ui, &fill_plain("app.blocked_how", en, &[("program", &program)]), |t| t);
                    } else {
                        ui.heading(t("app.not_saved", "The file wasn't saved"));
                        let values = [("name", &*crate::app::file_name(path)), ("reason", &**reason)];
                        wrapped(ui, &fill_plain("app.cant_save", "Couldn't save {name}: {reason}", &values), |t| t);
                    }
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        if *blocked && ui.button(t("app.open_setting", "Open the Windows setting")).clicked() {
                            self.open_page("windowsdefender://allowappthroughfolder/");
                        }
                        if ui.button(t("app.try_again", "Try again")).clicked() {
                            keep = false;
                            self.dialog = under.take().map(|d| *d);
                            self.answered(ctx, *ask, vec![path.clone()]);
                        }
                        if ui.button(t("app.save_elsewhere", "Save somewhere else...")).clicked() {
                            keep = false;
                            self.dialog = under.take().map(|d| *d);
                            self.ask = Some(*ask);
                        }
                        cancelled = ui.button(t("buttons.cancel", "Cancel")).clicked();
                    });
                }
                Dialog::Libraries => keep &= self.show_libraries(ui),
                Dialog::Address { id, text, problem } => {
                    ui.set_width(380.0);
                    ui.heading(t("toolBar.embeddable", "Web embed"));
                    paragraph(ui, "labels.link.hint", "The address of the page. It opens in your browser.");
                    let edit = egui::TextEdit::singleline(text).hint_text("https://example.com").desired_width(f32::INFINITY);
                    let edit = ui.add(edit);
                    if ui.memory(|m| m.focused().is_none()) && !edit.lost_focus() {
                        edit.request_focus();
                    }
                    if edit.changed() {
                        *problem = false;
                    }
                    if *problem {
                        ui.colored_label(BAD, t("publishDialog.errors.website", "That isn't a web address."));
                    }
                    ui.add_space(6.0);
                    let enter = edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    ui.horizontal(|ui| {
                        if ui.button(t("buttons.confirm", "OK")).clicked() || enter {
                            match web_address(text) {
                                Some(l) => {
                                    self.ed.edit(id, |e| e.link = Some(l));
                                    keep = false;
                                }
                                None => *problem = true,
                            }
                        }
                        if ui.button(t("buttons.cancel", "Cancel")).clicked() {
                            keep = false;
                        }
                    });
                }
                Dialog::Describe => keep &= self.describe(ui),
                Dialog::Preferences(page) => keep &= self.preferences(ui, page),
                Dialog::Export { .. } => {}
            }
            if matches!(dialog, Dialog::Export { .. }) {
                self.export_dialog(ui, &mut dialog, &mut keep);
            }
        });
        // the file window is above it
        let close = self.files.is_none() && modal.should_close();
        if let Dialog::CantSave { under, .. } = &mut dialog
            && keep
            && (close || cancelled)
        {
            self.dialog = under.take().map(|d| *d);
            self.after_save = None;
        } else if keep && !close && self.dialog.is_none() {
            self.dialog = Some(dialog);
        } else if matches!(dialog, Dialog::Describe) {
            // the answer isn't wanted any more
            self.describe.stop();
        }
    }

    fn export_dialog(&mut self, ui: &mut Ui, dialog: &mut Dialog, keep: &mut bool) {
        ui.set_width(420.0);
        ui.heading(t("imageExportDialog.header", "Export image"));
        let Dialog::Export { settings, selection, preview } = dialog else { return };
        let some = !self.ed.selected.is_empty();
        let scene = if *selection && some { self.ed.selection_scene() } else { self.ed.scene.clone() };

        // a preview of at most 400 by 240 points
        let key = format!("{} {} {} {}", settings.background, settings.dark, selection, self.front_tab());
        if preview.as_ref().is_none_or(|p| p.key != key) {
            let s = export::Settings { scale: 1.0, ..*settings };
            let images = &self.canvas.images;
            let cx = crate::raster::Context { dark: s.dark, canvas: scene.background(), files: &scene.files, images };
            let b = crate::raster::drawn_bounds(&scene.elements, &cx).expand(s.padding);
            let k = (800.0 / b.width()).min(480.0 / b.height()).min(2.0);
            let bg = s.background.then(|| color::resolve(scene.background(), s.dark));
            let texture = (!scene.elements.is_empty())
                .then(|| crate::raster::render_scene(&scene.elements, b, k, bg, &cx))
                .flatten()
                .map(|p| {
                    let size = [p.width() as usize, p.height() as usize];
                    let img = egui::ColorImage::from_rgba_premultiplied(size, p.data());
                    ui.ctx().load_texture("preview", img, egui::TextureOptions::LINEAR)
                });
            let size = if scene.elements.is_empty() { [0, 0] } else { [b.width().ceil() as u32, b.height().ceil() as u32] };
            *preview = Some(Preview { key, texture, size });
        }
        let shown = preview.as_ref().expect("just made");
        let (r, _) = ui.allocate_exact_size(vec2(420.0, 250.0), Sense::hover());
        checkerboard(ui.painter(), r, ui.visuals().dark_mode);
        match &shown.texture {
            Some(t) => {
                let k = (410.0 / t.resolution_vec2().x).min(240.0 / t.resolution_vec2().y).min(1.0);
                let at = Rect::from_center_size(r.center(), t.resolution_vec2() * k);
                let uv = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
                ui.painter().image(t.id(), at, uv, Color32::WHITE);
            }
            None => {
                ui.painter().text(r.center(), Align2::CENTER_CENTER, t("alerts.cannotExportEmptyCanvas", "The canvas is empty"), egui::FontId::proportional(14.0), Color32::GRAY);
            }
        }
        ui.horizontal(|ui| {
            ui.checkbox(&mut settings.background, t("imageExportDialog.label.withBackground", "Background"));
            ui.checkbox(&mut settings.dark, t("imageExportDialog.label.darkMode", "Dark mode"));
            if some {
                ui.checkbox(selection, t("imageExportDialog.label.onlySelected", "Only selected"));
            }
        });
        ui.horizontal(|ui| {
            ui.label(t("imageExportDialog.label.scale", "Scale"));
            for v in [1.0, 2.0, 3.0] {
                ui.selectable_value(&mut settings.scale, v, format!("{v}×"));
            }
            let px = shown.size.map(|v| (v as f64 * settings.scale) as u32);
            ui.label(RichText::new(format!("{} × {} px", px[0], px[1])).weak());
        });
        ui.horizontal(|ui| {
            ui.label("PowerPoint");
            let shapes = t("app.pptx_shapes", "Editable shapes");
            let images = t("app.pptx_images", "Images");
            let about = t("app.pptx_images_about", "Looks exactly like the drawing, but can't be edited there.");
            let mut changed = ui.selectable_value(&mut settings.pictures, false, shapes).changed();
            changed |= ui.selectable_value(&mut settings.pictures, true, images).on_hover_text(about).changed();
            if changed {
                self.prefs.slide_pictures = settings.pictures;
                self.save_preferences();
            }
        });
        let frames = scene.elements.iter().any(|e| e.kind == Kind::Frame);
        let about = if frames {
            t("app.export_pages", "PDF and PowerPoint get a page for each frame.")
        } else {
            t("app.export_one_page", "PDF and PowerPoint get one page for each frame. Without frames, everything is on one page.")
        };
        ui.add(egui::Label::new(RichText::new(about).weak()).wrap());
        ui.add_space(4.0);
        let settled = Dialog::Export { settings: *settings, selection: *selection, preview: None };
        let ready = !scene.elements.is_empty();
        ui.horizontal(|ui| {
            ui.label(t("buttons.saveAs", "Save as"));
            ui.add_enabled_ui(ready, |ui| {
                for (name, ask) in [("PNG", Ask::ExportPng), ("SVG", Ask::ExportSvg), ("PDF", Ask::ExportPdf), ("PowerPoint", Ask::ExportPptx)] {
                    if ui.button(name).clicked() {
                        self.ask = Some(ask);
                    }
                }
            });
        });
        ui.horizontal(|ui| {
            ui.add_enabled_ui(ready, |ui| {
                if ui.button(t("imageExportDialog.title.copyPngToClipboard", "Copy to clipboard")).clicked() {
                    self.dialog = Some(settled);
                    let ctx = ui.ctx().clone();
                    self.copy_png(&ctx);
                    *keep = false;
                }
            });
            if ui.button(t("buttons.close", "Close")).clicked() {
                *keep = false;
            }
        });
    }
}

fn heading(ui: &mut Ui, s: &str) {
    ui.add_space(2.0);
    ui.label(RichText::new(s).size(12.0));
}

/// A menu entry with its shortcut.
/// What's only on or off, in the order it's in the menus.
const SWITCHES: [(&str, Action); 7] = [
    (icons::GRID, Action::Grid),
    (icons::MAGNET, Action::Snap),
    (icons::BINDING, Action::Binding),
    (icons::MIDPOINT, Action::Midpoints),
    (icons::CUP, Action::Zen),
    (icons::EYE, Action::View),
    (icons::MAP, Action::Minimap),
];

/// What an entry of the menu of the selection does.
#[derive(Clone, Copy, PartialEq)]
enum Do {
    Act(Action),
    Cut,
    Copy,
    Paste,
    CopyText,
    WrapInFrame,
    RemoveFrame,
    SelectInside,
    EmptyFrame,
    AutoSize,
    UnbindText,
    BindText,
    WrapText,
    AddToLibrary,
    /// Opens a menu of its own.
    Arrange,
    Align(Align),
    /// Horizontally or not.
    Distribute(bool),
    EditLine,
    OpenLink,
    Address,
    Unlock,
    Delete,
}

struct Entry {
    icon: &'static str,
    label: String,
    keys: String,
    what: Do,
}

impl Entry {
    fn new(icon: &'static str, label: &str, keys: String, what: Do) -> Self {
        Entry { icon, label: label.into(), keys, what }
    }
}

/// Room for the longest entry with its shortcut.
fn menu_width<'a>(ui: &Ui, entries: impl Iterator<Item = (&'a str, &'a str)>) -> f32 {
    let wide = |s: &str, size: f32| {
        ui.painter().layout_no_wrap(s.into(), egui::FontId::proportional(size), Color32::BLACK).size().x
    };
    entries.map(|(label, keys)| 34.0 + wide(label, 13.0) + 24.0 + wide(keys, 11.0) + 32.0).fold(250.0, f32::max).ceil()
}

/// An entry that opens another menu beside it.
fn sub_menu<R>(ui: &mut Ui, icon: &str, label: &str, content: impl FnOnce(&mut Ui) -> R) -> Option<R> {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 27.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    let behind = ui.painter().add(egui::Shape::Noop);
    let v = ui.visuals().clone();
    let square = |x: f32, size: f32| Rect::from_center_size(egui::pos2(x, r.center().y), vec2(size, size));
    icons::paint(ui.painter(), square(r.left() + 16.0, 17.0), icon, v.text_color(), 1.2);
    icons::paint(ui.painter(), square(r.right() - 14.0, 14.0), icons::CHEVRON, v.text_color(), 1.3);
    let font = egui::FontId::proportional(13.0);
    ui.painter().text(r.left_center() + vec2(34.0, 0.0), Align2::LEFT_CENTER, label, font, v.text_color());
    let inner = egui::containers::menu::SubMenu::new().show(ui, &resp, content);
    if inner.is_some() || resp.hovered() || resp.has_focus() {
        ui.painter().set(behind, egui::Shape::rect_filled(r, 6.0, v.widgets.inactive.bg_fill));
    }
    inner.map(|i| i.inner)
}

/// An entry with an icon in front. Those that are on or off say which, with a tick at the end.
fn icon_item(ui: &mut Ui, icon: &str, label: &str, keys: &str, on: Option<bool>) -> bool {
    icon_row(ui, icon, label, keys, on, None)
}

fn icon_row(ui: &mut Ui, icon: &str, label: &str, keys: &str, on: Option<bool>, ink: Option<Color32>) -> bool {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 27.0), Sense::click());
    let enabled = ui.is_enabled();
    resp.widget_info(|| match on {
        Some(on) => egui::WidgetInfo::selected(egui::Role::CheckBox, enabled, on, label),
        None => egui::WidgetInfo::labeled(egui::Role::Button, enabled, label),
    });
    let v = ui.visuals();
    if resp.hovered() || resp.has_focus() {
        ui.painter().rect_filled(r, 6.0, v.widgets.inactive.bg_fill);
    }
    let square = |x: f32, size: f32| Rect::from_center_size(egui::pos2(x, r.center().y), vec2(size, size));
    let ink = ink.unwrap_or(v.text_color());
    icons::paint(ui.painter(), square(r.left() + 16.0, 17.0), icon, ink, 1.2);
    if on == Some(true) {
        icons::paint(ui.painter(), square(r.right() - 14.0, 16.0), icons::TICK, v.text_color(), 1.3);
    }
    let font = egui::FontId::proportional(13.0);
    ui.painter().text(r.left_center() + vec2(34.0, 0.0), Align2::LEFT_CENTER, label, font, ink);
    let font = egui::FontId::proportional(11.0);
    ui.painter().text(r.right_center() - vec2(32.0, 0.0), Align2::RIGHT_CENTER, keys, font, v.weak_text_color());
    if resp.clicked() {
        ui.close();
    }
    resp.clicked()
}

pub fn item(ui: &mut Ui, label: &str, keys: &str) -> bool {
    entry(ui, label, keys).clicked()
}

/// One that takes something away.
pub fn danger_item(ui: &mut Ui, label: &str) -> bool {
    ui.scope(|ui| {
        ui.visuals_mut().override_text_color = Some(BAD);
        item(ui, label, "")
    })
    .inner
}

fn entry(ui: &mut Ui, label: &str, keys: &str) -> egui::Response {
    let mut b = egui::Button::new(label);
    if !keys.is_empty() {
        b = b.shortcut_text(RichText::new(keys).size(11.0).weak());
    }
    let resp = ui.add(b.min_size(vec2(ui.available_width(), 26.0)));
    if resp.clicked() {
        ui.close();
    }
    resp
}

/// An entry of a menu at the top. They all have room for a tick in front, so they look alike.
fn top_row(ui: &mut Ui, icon: &str, label: &str, keys: &str, on: bool) -> egui::Response {
    let size = vec2(ui.available_width(), if icon.is_empty() { 26.0 } else { 27.0 });
    let (r, resp) = ui.allocate_exact_size(size, Sense::click());
    let v = ui.visuals();
    if resp.hovered() || resp.has_focus() {
        ui.painter().rect_filled(r, 6.0, v.widgets.inactive.bg_fill);
    }
    let square = |x: f32, size: f32| Rect::from_center_size(r.left_center() + vec2(x, 0.0), vec2(size, size));
    if on {
        icons::paint(ui.painter(), square(8.0, 16.0), icons::TICK, accent(v.dark_mode), 1.8);
    }
    let mut start = 20.0;
    if !icon.is_empty() {
        icons::paint(ui.painter(), square(start + 8.5, 17.0), icon, v.text_color(), 1.3);
        start += 25.0;
    }
    let font = egui::FontId::proportional(13.0);
    ui.painter().text(r.left_center() + vec2(start, 0.0), Align2::LEFT_CENTER, label, font, v.text_color());
    let font = egui::FontId::proportional(11.0);
    ui.painter().text(r.right_center() - vec2(8.0, 0.0), Align2::RIGHT_CENTER, keys, font, v.weak_text_color());
    resp
}

fn top_entry(ui: &mut Ui, label: &str, keys: &str) -> egui::Response {
    let resp = top_row(ui, "", label, keys, false);
    let enabled = ui.is_enabled();
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, format!("{label} {keys}").trim_end()));
    if resp.clicked() {
        ui.close();
    }
    resp
}

fn top_item(ui: &mut Ui, label: &str, keys: &str) -> bool {
    top_entry(ui, label, keys).clicked()
}

/// One that's on or off.
fn switch_item(ui: &mut Ui, label: &str, keys: &str, on: bool) -> bool {
    let resp = top_row(ui, "", label, keys, on);
    let enabled = ui.is_enabled();
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, enabled, on, label));
    if resp.clicked() {
        ui.close();
    }
    resp.clicked()
}

/// A tool, with a tick if the toolbar has it. The menu stays open.
fn tool_item(ui: &mut Ui, icon: &str, label: &str, keys: &str, on: bool) -> bool {
    let resp = top_row(ui, icon, label, keys, on);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, on, label));
    resp.clicked()
}

/// The button for what's most likely wanted.
pub fn first_button(ui: &mut Ui, text: &str, size: Vec2) -> egui::Response {
    let dark = ui.visuals().dark_mode;
    let ink = if dark { Color32::from_rgb(0x12, 0x12, 0x12) } else { Color32::WHITE };
    ui.add_sized(size, egui::Button::new(RichText::new(text).color(ink)).fill(accent(dark)))
}

/// A name that's being typed in the place where it's shown.
pub struct Naming {
    /// What it's for.
    pub id: String,
    text: String,
    pub fresh: bool,
}

impl Naming {
    pub fn new(id: String, text: String) -> Self {
        Naming { id, text, fresh: true }
    }

    /// Shows the field. Once that's over, gives the new name, or nothing if it was given up.
    pub fn show(&mut self, ui: &mut Ui, r: Rect, size: f32) -> Option<Option<String>> {
        let font = egui::FontId::proportional(size);
        let edit = egui::TextEdit::singleline(&mut self.text).font(font).margin(Margin::symmetric(4, 2));
        let out = ui.put(r, edit);
        if std::mem::take(&mut self.fresh) {
            out.request_focus();
            let end = egui::text::CCursor::new(self.text.chars().count());
            let mut state = egui::text_edit::TextEditState::load(ui.ctx(), out.id).unwrap_or_default();
            state.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(0), end)));
            state.store(ui.ctx(), out.id);
        } else if !out.has_focus() {
            let given_up = ui.input(|i| i.key_pressed(egui::Key::Escape));
            return Some((!given_up).then(|| self.text.trim().to_string()));
        }
        None
    }
}

/// A text that may take several lines.
pub fn paragraph(ui: &mut Ui, key: &str, english: &'static str) {
    wrapped(ui, plain(key, english), |t| t);
}

/// A text as it's read, with some style, on as many lines as it needs.
pub fn wrapped(ui: &mut Ui, text: &str, style: impl Fn(RichText) -> RichText) {
    if !is_rtl() {
        ui.label(style(RichText::new(text)));
        return;
    }
    let width = ui.available_width();
    let font = egui::TextStyle::Body.resolve(ui.style());
    let fits = |s: &str| ui.painter().layout_no_wrap(s.into(), font.clone(), Color32::BLACK).size().x <= width;
    let s = lines(text, fits);
    ui.add(egui::Label::new(style(RichText::new(s))).halign(egui::Align::Max));
}

/// Buttons of which one is on. Returns the one clicked.
fn choices<T: PartialEq + Copy>(ui: &mut Ui, now: &T, list: &[(T, &str, &str)]) -> Option<T> {
    ui.horizontal(|ui| {
        let mut out = None;
        for (v, icon, label) in list {
            if icon_button(ui, icon, label, v == now, true, 30.0, "").clicked() {
                out = Some(*v);
            }
        }
        out
    })
    .inner
}

fn actions<T: Copy, S: AsRef<str>>(ui: &mut Ui, list: &[(T, &str, S)]) -> Option<T> {
    ui.horizontal(|ui| {
        let mut out = None;
        for (v, icon, label) in list {
            if icon_button(ui, icon, label.as_ref(), false, true, 30.0, "").clicked() {
                out = Some(*v);
            }
        }
        out
    })
    .inner
}

fn checkerboard(p: &egui::Painter, r: Rect, dark: bool) {
    let (a, b) = if dark { (40, 50) } else { (245, 232) };
    p.rect_filled(r, 0.0, Color32::from_gray(a));
    let n = 10.0;
    for y in 0..(r.height() / n).ceil() as i32 {
        for x in 0..(r.width() / n).ceil() as i32 {
            if (x + y) % 2 == 0 {
                let c = Rect::from_min_size(r.min + vec2(x as f32 * n, y as f32 * n), vec2(n, n));
                p.rect_filled(c.intersect(r), 0.0, Color32::from_gray(b));
            }
        }
    }
}

fn swatch(ui: &mut Ui, css: &str, on: bool, dark: bool, size: f32, label: &str) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(size, size), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::ColorWell, true, on, label));
    let c = color::resolve(css, dark);
    let inner = r.shrink(2.0);
    if c.3 == 0 {
        checkerboard(ui.painter(), inner, ui.visuals().dark_mode);
    } else {
        ui.painter().rect_filled(inner, 4.0, Color32::from_rgba_unmultiplied(c.0, c.1, c.2, c.3));
    }
    let edge = ui.visuals().text_color().gamma_multiply(0.2);
    ui.painter().rect_stroke(inner, 4.0, Stroke::new(1.0, edge), egui::StrokeKind::Inside);
    if on || resp.hovered() || resp.has_focus() {
        let k = if on { 1.0 } else { 0.4 };
        let s = Stroke::new(1.5, accent(ui.visuals().dark_mode).gamma_multiply(k));
        ui.painter().rect_stroke(r, 5.0, s, egui::StrokeKind::Inside);
    }
    resp.on_hover_text(css)
}

/// Quick picks, and the current colour, which opens the full palette.
pub fn color_row(ui: &mut Ui, id: &str, picks: &[&str; 5], now: &str, dark: bool) -> Option<String> {
    let mut out = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        for c in picks {
            if swatch(ui, c, *c == now, dark, 26.0, &format!("{id} {c}")).clicked() {
                out = Some(c.to_string());
            }
        }
        ui.separator();
        let more = swatch(ui, now, false, dark, 26.0, &format!("{id} palette"));
        egui::Popup::menu(&more)
            .id(ui.scope_id().with((id, "palette")))
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| {
                ui.spacing_mut().item_spacing = vec2(3.0, 3.0);
                ui.horizontal(|ui| {
                    for c in ["transparent", "#ffffff", "#1e1e1e"] {
                        if swatch(ui, c, c == now, dark, 24.0, c).clicked() {
                            out = Some(c.into());
                        }
                    }
                });
                for shade in 0..5 {
                    ui.horizontal(|ui| {
                        for (_, shades) in color::PALETTE {
                            let c = shades[shade];
                            if swatch(ui, c, c == now, dark, 24.0, c).clicked() {
                                out = Some(c.into());
                            }
                        }
                    });
                }
                ui.horizontal(|ui| {
                    ui.label(t("colorPicker.hexCode", "Hex"));
                    let key = ui.scope_id().with("hex");
                    let mut s = ui.data(|d| d.get_temp::<String>(key)).unwrap_or_else(|| now.to_string());
                    let edit = ui.add(egui::TextEdit::singleline(&mut s).desired_width(110.0));
                    if edit.changed() {
                        let t = s.trim().trim_start_matches('#').to_string();
                        // wait for a complete colour
                        let hex = matches!(t.len(), 3 | 6 | 8) && t.bytes().all(|b| b.is_ascii_hexdigit());
                        if hex {
                            out = Some(format!("#{t}"));
                        } else if color::parse(s.trim()).is_some() && !s.starts_with('#') {
                            out = Some(s.trim().to_string());
                        }
                    }
                    if edit.has_focus() || edit.changed() {
                        ui.data_mut(|d| d.insert_temp(key, s));
                    } else {
                        ui.data_mut(|d| d.remove::<String>(key));
                    }
                });
            });
    });
    out
}
