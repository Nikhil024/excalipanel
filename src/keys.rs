//! The keyboard shortcuts. Each can be changed, and no two things ever share one.

use crate::app::Tool;
use crate::editor::{Align, Order};
use crate::lang::{plain, t};
use crate::ui::TOOLS;
use egui::{Key, Modifiers};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::LazyLock;

/// What a shortcut does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Tool(Tool),
    KeepTool,
    ZoomIn,
    ZoomOut,
    ResetZoom,
    Fit,
    FitSelection,
    Grid,
    Snap,
    /// Arrows attach to shapes.
    Binding,
    /// To the middles of their sides as well.
    Midpoints,
    /// Only the tools around the drawing.
    Zen,
    /// The drawing can only be looked at.
    View,
    Minimap,
    Dark,
    Present,
    /// The panel with the slides.
    Slides,
    /// The panel with things to draw with again.
    Library,
    Preferences,
    Shortcuts,
    New,
    Open,
    Save,
    SaveAs,
    Close,
    NextTab,
    PreviousTab,
    Export,
    Undo,
    Redo,
    SelectAll,
    CopyPng,
    CopySvg,
    CopyStyle,
    PasteStyle,
    Duplicate,
    Group,
    Ungroup,
    Order(Order),
    Align(Align),
    FlipX,
    FlipY,
    Lock,
}

/// Where it is in the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Tools,
    View,
    Editor,
}

pub struct Shortcut {
    pub action: Action,
    pub section: Section,
    /// What it's called in the settings file.
    id: &'static str,
    /// The original's text, and ours in English. Tools have theirs already.
    name: (&'static str, &'static str),
    /// As long as the user doesn't change them. Empty if it has none.
    keys: &'static str,
}

/// Everything that can have a shortcut, in the order it's listed.
pub const SHORTCUTS: [Shortcut; 67] = {
    const fn tool(tool: Tool, id: &'static str, keys: &'static str) -> Shortcut {
        Shortcut { action: Action::Tool(tool), section: Section::Tools, id, name: ("", ""), keys }
    }
    const fn view(action: Action, id: &'static str, key: &'static str, name: &'static str, keys: &'static str) -> Shortcut {
        Shortcut { action, section: Section::View, id, name: (key, name), keys }
    }
    const fn edit(action: Action, id: &'static str, key: &'static str, name: &'static str, keys: &'static str) -> Shortcut {
        Shortcut { action, section: Section::Editor, id, name: (key, name), keys }
    }
    use Action as A;
    [
        tool(Tool::Hand, "hand", "H"),
        tool(Tool::Select, "select", "V"),
        tool(Tool::Lasso, "lasso", ""),
        tool(Tool::Rectangle, "rectangle", "R"),
        tool(Tool::Diamond, "diamond", "D"),
        tool(Tool::Ellipse, "ellipse", "O"),
        tool(Tool::Arrow, "arrow", "A"),
        tool(Tool::Line, "line", "L"),
        tool(Tool::Draw, "draw", "P"),
        tool(Tool::Sketch, "draw_to_shape", "Shift+X"),
        tool(Tool::Text, "text", "T"),
        tool(Tool::Note, "note", "N"),
        tool(Tool::Image, "image", ""),
        tool(Tool::Frame, "frame", "F"),
        tool(Tool::Embed, "embed", ""),
        tool(Tool::Fill, "fill", "B"),
        tool(Tool::Eraser, "eraser", "E"),
        tool(Tool::Laser, "laser", "K"),
        tool(Tool::Diagram, "text_to_diagram", "M"),
        Shortcut {
            action: A::KeepTool,
            section: Section::Tools,
            id: "keep_tool",
            name: ("toolBar.lock", "Keep selected tool active after drawing"),
            keys: "Q",
        },
        view(A::ZoomIn, "zoom_in", "buttons.zoomIn", "Zoom in", "Ctrl++"),
        view(A::ZoomOut, "zoom_out", "buttons.zoomOut", "Zoom out", "Ctrl+-"),
        view(A::ResetZoom, "reset_zoom", "buttons.resetZoom", "Reset zoom", "Ctrl+0"),
        view(A::Fit, "zoom_to_fit", "helpDialog.zoomToFit", "Zoom to fit all elements", "Shift+1"),
        view(A::FitSelection, "zoom_to_selection", "helpDialog.zoomToSelection", "Zoom to selection", "Shift+2"),
        view(A::Grid, "grid", "labels.toggleGrid", "Show or hide the grid", "Ctrl+'"),
        view(A::Snap, "snap_to_objects", "buttons.objectsSnapMode", "Snap to objects", "Alt+S"),
        view(A::Binding, "arrow_binding", "labels.arrowBinding", "Arrow binding", ""),
        view(A::Midpoints, "snap_to_midpoints", "labels.midpointSnapping", "Snap to midpoints", ""),
        view(A::Zen, "zen_mode", "buttons.zenMode", "Zen mode", "Alt+Z"),
        view(A::View, "view_mode", "labels.viewMode", "View mode", "Alt+R"),
        view(A::Minimap, "minimap", "labels.minimap", "Minimap", ""),
        view(A::Dark, "dark_mode", "labels.toggleTheme", "Toggle light/dark theme", "Alt+Shift+D"),
        view(A::Present, "present", "app.present", "Start presentation", "F5"),
        view(A::Slides, "slides", "app.slides", "Slides", "F4"),
        view(A::Library, "library", "toolBar.library", "Library", "F6"),
        view(A::Preferences, "preferences", "labels.preferences", "Preferences", "Ctrl+K"),
        view(A::Shortcuts, "shortcuts", "helpDialog.shortcuts", "Keyboard shortcuts", "?"),
        edit(A::New, "new", "app.new", "New", "Ctrl+N"),
        edit(A::Open, "open", "buttons.load", "Open", "Ctrl+O"),
        edit(A::Save, "save", "buttons.save", "Save", "Ctrl+S"),
        edit(A::SaveAs, "save_as", "buttons.saveAs", "Save as", "Ctrl+Shift+S"),
        edit(A::Close, "close", "buttons.close", "Close", "Ctrl+W"),
        edit(A::NextTab, "next_tab", "app.next_tab", "Next tab", "Ctrl+Tab"),
        edit(A::PreviousTab, "previous_tab", "app.previous_tab", "Previous tab", "Ctrl+Shift+Tab"),
        edit(A::Export, "export", "buttons.exportImage", "Export image...", "Ctrl+Shift+E"),
        edit(A::Undo, "undo", "buttons.undo", "Undo", "Ctrl+Z"),
        edit(A::Redo, "redo", "buttons.redo", "Redo", "Ctrl+Shift+Z"),
        edit(A::SelectAll, "select_all", "labels.selectAll", "Select all", "Ctrl+A"),
        edit(A::CopyPng, "copy_as_png", "labels.copyAsPng", "Copy to clipboard as PNG", "Alt+Shift+C"),
        edit(A::CopySvg, "copy_as_svg", "labels.copyAsSvg", "Copy to clipboard as SVG", ""),
        edit(A::CopyStyle, "copy_styles", "labels.copyStyles", "Copy styles", "Ctrl+Alt+C"),
        edit(A::PasteStyle, "paste_styles", "labels.pasteStyles", "Paste styles", "Ctrl+Alt+V"),
        edit(A::Duplicate, "duplicate", "labels.duplicateSelection", "Duplicate", "Ctrl+D"),
        edit(A::Group, "group", "labels.group", "Group selection", "Ctrl+G"),
        edit(A::Ungroup, "ungroup", "labels.ungroup", "Ungroup selection", "Ctrl+Shift+G"),
        edit(A::Order(Order::Back), "send_to_back", "labels.sendToBack", "Send to back", "Ctrl+Shift+["),
        edit(A::Order(Order::Backward), "send_backward", "labels.sendBackward", "Send backward", "Ctrl+["),
        edit(A::Order(Order::Forward), "bring_forward", "labels.bringForward", "Bring forward", "Ctrl+]"),
        edit(A::Order(Order::Front), "bring_to_front", "labels.bringToFront", "Bring to front", "Ctrl+Shift+]"),
        edit(A::Align(Align::Left), "align_left", "labels.alignLeft", "Align left", "Ctrl+Shift+Left"),
        edit(A::Align(Align::Right), "align_right", "labels.alignRight", "Align right", "Ctrl+Shift+Right"),
        edit(A::Align(Align::Top), "align_top", "labels.alignTop", "Align top", "Ctrl+Shift+Up"),
        edit(A::Align(Align::Bottom), "align_bottom", "labels.alignBottom", "Align bottom", "Ctrl+Shift+Down"),
        edit(A::FlipX, "flip_horizontal", "labels.flipHorizontal", "Flip horizontal", "Shift+H"),
        edit(A::FlipY, "flip_vertical", "labels.flipVertical", "Flip vertical", "Shift+V"),
        edit(A::Lock, "lock", "helpDialog.toggleElementLock", "Lock selection", "Ctrl+Shift+L"),
    ]
};

impl Action {
    fn text(self) -> (&'static str, &'static str) {
        match self {
            Action::Tool(tool) => TOOLS.iter().find(|i| i.tool == tool).expect("every tool").name,
            _ => SHORTCUTS[self.place()].name,
        }
    }

    pub fn name(self) -> &'static str {
        let (key, english) = self.text();
        t(key, english)
    }

    /// The same, to be put into another text.
    pub fn plain_name(self) -> &'static str {
        let (key, english) = self.text();
        plain(key, english)
    }

    fn place(self) -> usize {
        SHORTCUTS.iter().position(|s| s.action == self).expect("every action")
    }

    /// Its keys before anything is changed.
    pub fn default_keys(self) -> Option<Combo> {
        static ALL: LazyLock<Vec<Option<Combo>>> = LazyLock::new(|| SHORTCUTS.iter().map(|s| Combo::parse(s.keys)).collect());
        ALL[self.place()]
    }

    /// These are of use on the page that's there while no drawing is open.
    pub fn works_without_drawing(self) -> bool {
        use Action::*;
        matches!(self, New | Open | Preferences | Shortcuts | Dark)
    }

    /// These don't change the drawing.
    pub fn works_in_view_mode(self) -> bool {
        use Action::*;
        let tool = matches!(self, Tool(crate::app::Tool::Hand | crate::app::Tool::Laser));
        let view = matches!(self, ZoomIn | ZoomOut | ResetZoom | Fit | FitSelection | Grid | Zen | View | Minimap | Present);
        let file = matches!(self, Save | SaveAs | Close | NextTab | PreviousTab | Export | CopyPng | CopySvg);
        tool || view || file || self.works_without_drawing()
    }

    /// These are of use while writing a text as well.
    pub fn works_while_typing(self) -> bool {
        use Action::*;
        matches!(self, New | Open | Save | SaveAs | Close | NextTab | PreviousTab | Preferences)
    }
}

/// Keys that are pressed together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Combo {
    ctrl: bool,
    alt: bool,
    shift: bool,
    key: Key,
}

/// What's written on a key, as far as that's a sign.
fn sign(k: Key) -> Option<&'static str> {
    Some(match k {
        Key::Plus => "+",
        Key::Minus => "-",
        Key::Comma => ",",
        Key::Period => ".",
        Key::Slash => "/",
        Key::Backslash => "\\",
        Key::Semicolon => ";",
        Key::Colon => ":",
        Key::Quote => "'",
        Key::Backtick => "`",
        Key::Pipe => "|",
        Key::Questionmark => "?",
        Key::Exclamationmark => "!",
        Key::OpenBracket => "[",
        Key::CloseBracket => "]",
        Key::OpenCurlyBracket => "{",
        Key::CloseCurlyBracket => "}",
        Key::Equals => "=",
        _ => return None,
    })
}

fn key_name(k: Key) -> &'static str {
    sign(k).unwrap_or(k.name())
}

fn is_letter(k: Key) -> bool {
    (Key::A..=Key::Z).contains(&k)
}

/// Letters, digits and signs.
fn is_character(k: Key) -> bool {
    key_name(k).len() == 1
}

impl Combo {
    pub fn new(key: Key, m: Modifiers) -> Self {
        // the same key on most keyboards; and whether these take Shift depends on the keyboard
        let key = if key == Key::Equals { Key::Plus } else { key };
        let shift = m.shift && !matches!(key, Key::Plus | Key::Questionmark);
        Combo { ctrl: m.command, alt: m.alt, shift, key }
    }

    /// What was pressed, and what else that may stand for: signs are on other keys, or missing,
    /// on many keyboards, so that the place of a key counts too.
    pub fn pressed(key: Key, physical: Option<Key>, m: Modifiers) -> (Combo, Option<Combo>) {
        let has_place = |p: &Key| is_character(key) && is_character(*p) && !is_letter(key) && !is_letter(*p);
        let place = physical.filter(has_place);
        if m.shift && key == Key::Slash && place.is_none_or(|p| p == key) {
            return (Combo::new(Key::Questionmark, m), None);
        }
        match place {
            // Shift+1 rather than the sign that makes
            Some(p) if m.shift && !matches!(key, Key::Questionmark | Key::Plus) => (Combo::new(p, m), None),
            Some(p) if p != key => (Combo::new(key, m), Some(Combo::new(p, m))),
            _ => (Combo::new(key, m), None),
        }
    }

    pub fn is(self, key: Key) -> bool {
        self == Combo::new(key, Modifiers::NONE)
    }

    /// Whether it can be chosen. The others do something fixed here, or in Windows.
    pub fn is_free(self) -> bool {
        match self.key {
            // cut, copy and paste
            Key::C | Key::X | Key::V => !self.ctrl || self.alt || self.shift,
            Key::F4 => !self.alt,
            // move the selection, or go from button to button
            Key::ArrowLeft | Key::ArrowRight | Key::ArrowUp | Key::ArrowDown | Key::Tab => self.ctrl,
            Key::Home | Key::End | Key::PageUp | Key::PageDown => true,
            k => is_character(k) || (Key::F1..=Key::F24).contains(&k),
        }
    }

    /// Whether it's of no use for writing.
    pub fn is_free_while_typing(self) -> bool {
        use Key::*;
        let edits = matches!(self.key, A | Y | Z | ArrowLeft | ArrowRight | ArrowUp | ArrowDown | Home | End);
        self.ctrl && !self.alt && !edits || (F1..=F24).contains(&self.key)
    }

    fn write(self, key: &str) -> String {
        let mut s = String::new();
        for (on, name) in [(self.ctrl, "Ctrl+"), (self.alt, "Alt+"), (self.shift, "Shift+")] {
            if on {
                s += name;
            }
        }
        s + key
    }

    /// As it's shown.
    pub fn label(self) -> String {
        self.write(match self.key {
            Key::ArrowLeft => plain("labels.left", "Left"),
            Key::ArrowRight => plain("labels.right", "Right"),
            Key::ArrowUp => plain("app.up", "Up"),
            Key::ArrowDown => plain("app.down", "Down"),
            k => key_name(k),
        })
    }

    fn parse(s: &str) -> Option<Self> {
        let mut m = Modifiers::NONE;
        let mut rest = s;
        for (name, part) in [("Ctrl+", Modifiers::COMMAND), ("Alt+", Modifiers::ALT), ("Shift+", Modifiers::SHIFT)] {
            if let Some(r) = rest.strip_prefix(name) {
                (rest, m) = (r, m | part);
            }
        }
        Key::ALL.iter().find(|k| key_name(**k) == rest).map(|k| Combo::new(*k, m))
    }
}

/// The shortcuts as the user has them: only what was changed, `None` being without one.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(from = "BTreeMap<String, String>", into = "BTreeMap<String, String>")]
pub struct Keys(Vec<(Action, Option<Combo>)>);

impl From<BTreeMap<String, String>> for Keys {
    /// The file may have been edited, or be from another version: what makes no sense is left out.
    fn from(file: BTreeMap<String, String>) -> Self {
        let mut out = Keys::default();
        for s in &SHORTCUTS {
            let Some(keys) = file.get(s.id) else { continue };
            let combo = Combo::parse(keys).filter(|c| c.is_free());
            let twice = combo.is_some() && out.0.iter().any(|(_, c)| *c == combo);
            if combo.is_some() && !twice || keys.is_empty() {
                out.0.push((s.action, combo));
            }
        }
        out
    }
}

impl From<Keys> for BTreeMap<String, String> {
    fn from(keys: Keys) -> Self {
        let text = |c: Option<Combo>| c.map_or(String::new(), |c| c.write(key_name(c.key)));
        keys.0.into_iter().map(|(a, c)| (SHORTCUTS[a.place()].id.to_string(), text(c))).collect()
    }
}

impl Keys {
    pub fn get(&self, action: Action) -> Option<Combo> {
        if let Some((_, c)) = self.0.iter().find(|(a, _)| *a == action) {
            return *c;
        }
        // what the user chose for something else is no longer its own
        action.default_keys().filter(|d| !self.0.iter().any(|(_, c)| c.as_ref() == Some(d)))
    }

    /// Empty if it has none.
    pub fn label(&self, action: Action) -> String {
        self.get(action).map_or(String::new(), Combo::label)
    }

    /// What has this shortcut.
    pub fn user(&self, combo: Combo) -> Option<Action> {
        SHORTCUTS.iter().map(|s| s.action).find(|a| self.get(*a) == Some(combo))
    }

    /// What a press of a key is to do.
    pub fn find(&self, key: Key, physical: Option<Key>, m: Modifiers) -> Option<Action> {
        let (first, second) = Combo::pressed(key, physical, m);
        self.user(first).or_else(|| self.user(second?))
    }

    /// Gives it a shortcut, taking that from what had it.
    pub fn set(&mut self, action: Action, combo: Option<Combo>) {
        self.0.retain(|(a, _)| *a != action);
        for (_, c) in &mut self.0 {
            if combo.is_some() && *c == combo {
                *c = None;
            }
        }
        if combo != action.default_keys() {
            self.0.push((action, combo));
        }
        self.0.retain(|(a, c)| *c != a.default_keys());
    }

    pub fn is_changed(&self, action: Action) -> bool {
        self.get(action) != action.default_keys()
    }

    pub fn any_changed(&self) -> bool {
        !self.0.is_empty()
    }

    pub fn reset(&mut self) {
        self.0.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CTRL: Modifiers = Modifiers::COMMAND;
    const SHIFT: Modifiers = Modifiers::SHIFT;

    fn no_two_the_same(k: &Keys) {
        let all: Vec<Combo> = SHORTCUTS.iter().filter_map(|s| k.get(s.action)).collect();
        for (i, c) in all.iter().enumerate() {
            assert!(!all[..i].contains(c), "{c:?}");
        }
    }

    #[test]
    fn the_defaults_are_right() {
        let k = Keys::default();
        no_two_the_same(&k);
        for (i, s) in SHORTCUTS.iter().enumerate() {
            assert_eq!(s.action.place(), i, "{} is there twice", s.id);
            assert_eq!(k.label(s.action), s.keys);
            assert!(k.get(s.action).is_none_or(Combo::is_free), "{}", s.id);
            assert!(!s.action.works_while_typing() || k.get(s.action).unwrap().is_free_while_typing(), "{}", s.id);
            assert!(!s.action.name().is_empty());
        }
        assert!(TOOLS.iter().all(|i| SHORTCUTS.iter().any(|s| s.action == Action::Tool(i.tool))));
    }

    #[test]
    fn no_two_things_share_a_shortcut() {
        let mut k = Keys::default();
        let (d, u) = (Combo::parse("Ctrl+D"), Combo::parse("Ctrl+U"));
        k.set(Action::Group, d);
        no_two_the_same(&k);
        assert_eq!((k.get(Action::Group), k.get(Action::Duplicate)), (d, None));
        k.set(Action::Duplicate, u);
        k.set(Action::Lock, u);
        no_two_the_same(&k);
        assert_eq!((k.get(Action::Lock), k.get(Action::Duplicate)), (u, None));
        // it can have its own back
        k.set(Action::Duplicate, d);
        no_two_the_same(&k);
        assert_eq!((k.get(Action::Duplicate), k.get(Action::Group)), (d, None));
        k.set(Action::Undo, None);
        assert_eq!(k.find(Key::Z, None, CTRL), None);
        let s = serde_json::to_string(&k).unwrap();
        assert_eq!(s, r#"{"group":"","lock":"Ctrl+U","undo":""}"#);
        let again: Keys = serde_json::from_str(&s).unwrap();
        assert!(SHORTCUTS.iter().all(|s| again.get(s.action) == k.get(s.action)));
        k.reset();
        assert!(!k.any_changed() && k.get(Action::Undo) == Combo::parse("Ctrl+Z"));
    }

    #[test]
    fn a_damaged_file_does_no_harm() {
        let s = r#"{"undo":"Ctrl+U","redo":"Ctrl+U","lock":"Ctrl+C","grid":"nonsense","of_the_future":"J","save":"Ctrl+D"}"#;
        let k: Keys = serde_json::from_str(s).unwrap();
        no_two_the_same(&k);
        assert_eq!((k.label(Action::Undo), k.label(Action::Redo)), ("Ctrl+U".into(), "Ctrl+Shift+Z".into()));
        assert_eq!(k.label(Action::Save), "Ctrl+D");
        assert_eq!(k.label(Action::Duplicate), "");
        assert_eq!(k.label(Action::Lock), "Ctrl+Shift+L");
        assert_eq!(k.label(Action::Grid), "Ctrl+'");
    }

    /// Signs are elsewhere on other keyboards.
    #[test]
    fn other_keyboards_work() {
        let k = Keys::default();
        let find = |key, physical, m| k.find(key, Some(physical), m);
        let shift_ctrl = CTRL | SHIFT;
        // American
        assert_eq!(find(Key::Exclamationmark, Key::Num1, SHIFT), Some(Action::Fit));
        assert_eq!(find(Key::Num2, Key::Num2, SHIFT), Some(Action::FitSelection));
        assert_eq!(find(Key::Questionmark, Key::Slash, SHIFT), Some(Action::Shortcuts));
        assert_eq!(find(Key::OpenCurlyBracket, Key::OpenBracket, shift_ctrl), Some(Action::Order(Order::Back)));
        assert_eq!(find(Key::Equals, Key::Equals, CTRL), Some(Action::ZoomIn));
        assert_eq!(find(Key::Plus, Key::Equals, shift_ctrl), Some(Action::ZoomIn));
        // German: + is where ] is, - is where / is, and ü where [ is
        assert_eq!(find(Key::Plus, Key::CloseBracket, CTRL), Some(Action::ZoomIn));
        assert_eq!(find(Key::Minus, Key::Slash, CTRL), Some(Action::ZoomOut));
        assert_eq!(find(Key::OpenBracket, Key::OpenBracket, CTRL), Some(Action::Order(Order::Backward)));
        assert_eq!(find(Key::Questionmark, Key::Minus, SHIFT), Some(Action::Shortcuts));
        assert_eq!(find(Key::Slash, Key::Num7, SHIFT), None);
        assert_eq!(find(Key::Z, Key::Y, CTRL), Some(Action::Undo));
        // French: A is where Q is, and digits need Shift
        assert_eq!(find(Key::A, Key::Q, Modifiers::NONE), Some(Action::Tool(Tool::Arrow)));
        assert_eq!(find(Key::Num1, Key::Num1, SHIFT), Some(Action::Fit));
        let mut none = Keys::default();
        none.set(Action::Tool(Tool::Arrow), None);
        assert_eq!(none.find(Key::A, Some(Key::Q), Modifiers::NONE), None);
    }
}
