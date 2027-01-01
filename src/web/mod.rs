//! What's different in a browser. `docs/architecture/browser.md` tells how it's built, and what isn't there.
//!
//! The page that the app is on is in `service/editor`. What only a script can do is in its `page.js`, and what comes of that later,
//! such as a file that somebody chose, waits here until the app looks.

mod ask;
mod page;
#[cfg(feature = "browser-tests")]
mod seen;

use crate::app::App;
use crate::keys::Keys;
use crate::shared::Account;
use egui::{Context, Key, Modifiers};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use wasm_bindgen::prelude::*;

/// Something that happened to the page.
enum News {
    Text { text: String, plain: bool },
    /// A picture from the clipboard.
    Picture(Vec<u8>),
    Dropped(PathBuf),
    /// The clipboard can't be read.
    Shut,
    /// Somebody looks at the page again, or the network is back.
    Back,
    /// The page doesn't fill the screen any more.
    Small,
}

/// What somebody has the page keep in mind while it's open.
#[derive(Default)]
struct Page {
    ctx: Option<Context>,
    news: Vec<News>,
    /// What was chosen or dropped. The app knows these by paths, as it does on a computer.
    files: HashMap<PathBuf, Vec<u8>>,
    /// How many files there were, so that no two have the same path.
    count: usize,
    choosing: Option<Sender<Vec<PathBuf>>>,
    keys: Keys,
}

thread_local! {
    static PAGE: RefCell<Page> = RefCell::default();
    static UNSENT: Cell<usize> = const { Cell::new(0) };
}

fn page<T>(f: impl FnOnce(&mut Page) -> T) -> T {
    PAGE.with_borrow_mut(f)
}

fn happens(n: News) {
    let ctx = page(|p| {
        p.news.push(n);
        p.ctx.clone()
    });
    if let Some(c) = ctx {
        c.request_repaint();
    }
}

mod js {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(raw_module = "./page.js")]
    extern "C" {
        /// Has somebody choose files. They come by `chosen`.
        pub fn choose(endings: &str, several: bool);
        /// Gives a file to the browser, which puts it where downloads go.
        pub fn save(name: &str, bytes: &[u8]);
        pub fn copy(text: &str);
        /// Without https browsers don't.
        pub fn can_copy_pictures() -> bool;
        /// Reads the clipboard, if the browser lets it. What's in it comes by `pasted` or `picture`.
        pub fn paste(plain: bool);
        pub fn open_outside(address: &str);
        /// Leaves this page.
        pub fn go(path: &str);
        pub fn full_screen(on: bool);
        pub fn title(text: &str);
        pub fn setting() -> Option<String>;
        pub fn keep_setting(text: &str);
        /// Keys of AI services that somebody has this browser remember. An empty one is forgotten.
        pub fn key(whose: &str) -> Option<String>;
        pub fn keep_key(whose: &str, key: &str);
        /// The one address that the page may ask besides the server.
        pub fn may_ask() -> Option<String>;
    }
}

// ----------------------------------------------------------------- what the page tells

/// What a page is for.
pub(crate) struct Place {
    /// Whether it's a board and not a landscape.
    pub board: bool,
    pub id: String,
    pub thread: Option<String>,
    pub object: Option<String>,
    /// A board that's to be brought into the landscape.
    pub bring: Option<String>,
}

/// Starts the app on a canvas, for whoever is signed in, with a landscape or a board of the server that the page is from.
#[wasm_bindgen]
#[allow(clippy::too_many_arguments)]
pub async fn start(canvas: web_sys::HtmlCanvasElement, board: bool, id: String, thread: Option<String>, object: Option<String>, bring: Option<String>, user: String, name: String, email: String) -> Result<(), JsValue> {
    let server = web_sys::window().and_then(|w| w.location().origin().ok()).ok_or("There's no page")?;
    let account = Account { server, user, name, email, token: String::new() };
    let options = eframe::WebOptions {
        // the page hands on what's copied, once the app has said what that is
        should_stop_propagation: Box::new(|e| !matches!(e, egui::Event::Copy | egui::Event::Cut)),
        ..Default::default()
    };
    let run = eframe::WebRunner::new();
    let make = move |cc: &eframe::CreationContext| {
        page(|p| p.ctx = Some(cc.egui_ctx.clone()));
        #[cfg(feature = "browser-tests")]
        cc.egui_ctx.enable_accesskit();
        Ok(Box::new(App::in_a_page(&cc.egui_ctx, account, Place { board, id, thread, object, bring })) as Box<dyn eframe::App>)
    };
    run.start(canvas, options, Box::new(make)).await?;
    // it's there for as long as the page is
    std::mem::forget(run);
    Ok(())
}

/// Whether the app does something with these keys, so that the browser is to leave them alone.
#[wasm_bindgen]
pub fn takes(key: &str, place: &str, command: bool, alt: bool, shift: bool) -> bool {
    let named = |s: &str| Key::from_name(s.strip_prefix("Key").or(s.strip_prefix("Digit")).filter(|s| s.len() == 1).unwrap_or(s));
    let m = Modifiers { alt, shift, command, ..Default::default() };
    let physical = named(place);
    named(key).or(physical).and_then(|k| page(|p| p.keys.find(k, physical, m))).is_some()
}

#[wasm_bindgen]
pub fn pasted(text: String, plain: bool) {
    happens(News::Text { text, plain });
}

#[wasm_bindgen]
pub fn picture(bytes: Vec<u8>) {
    happens(News::Picture(bytes));
}

fn put(name: &str, bytes: Vec<u8>) -> PathBuf {
    page(|p| {
        p.count += 1;
        let path = PathBuf::from(p.count.to_string()).join(name.replace(['/', '\\'], "-"));
        p.files.insert(path.clone(), bytes);
        path
    })
}

/// One of the files that were asked for. After the last one there's one without a name.
#[wasm_bindgen]
pub fn chosen(names: Vec<String>, files: js_sys::Array) {
    let all = names.iter().zip(files.iter()).map(|(n, b)| put(n, js_sys::Uint8Array::new(&b).to_vec())).collect();
    let (to, ctx) = page(|p| (p.choosing.take(), p.ctx.clone()));
    if let (Some(to), Some(ctx)) = (to, ctx) {
        let _ = to.send(all);
        ctx.request_repaint();
    }
}

#[wasm_bindgen]
pub fn dropped(name: &str, bytes: Vec<u8>) {
    happens(News::Dropped(put(name, bytes)));
}

#[wasm_bindgen]
pub fn back() {
    happens(News::Back);
}

#[wasm_bindgen]
pub fn small() {
    happens(News::Small);
}

/// The browser didn't let the page read the clipboard.
#[wasm_bindgen]
pub fn cannot_paste() {
    happens(News::Shut);
}

/// How much would be lost if the page was closed now.
#[wasm_bindgen]
pub fn unsent() -> usize {
    UNSENT.get()
}

// ----------------------------------------------------------------- what the app asks for

/// Opens an address in a tab of its own, which never learns where it was opened from.
pub(crate) fn open_outside(address: impl AsRef<std::ffi::OsStr>) -> std::io::Result<()> {
    js::open_outside(&address.as_ref().to_string_lossy());
    Ok(())
}

pub(crate) fn choose(endings: &[&str], several: bool) -> Receiver<Vec<PathBuf>> {
    let (tx, rx) = channel();
    page(|p| {
        p.choosing = Some(tx);
        // those from before were read
        p.files.clear();
    });
    // nothing is for all of them
    let endings: Vec<String> = endings.iter().filter(|_| !endings.contains(&"*")).map(|e| format!(".{e}")).collect();
    js::choose(&endings.join(","), several);
    rx
}

/// Reads what was chosen or dropped.
pub(crate) fn read(path: &Path) -> std::io::Result<Vec<u8>> {
    page(|p| p.files.get(path).cloned()).ok_or_else(|| std::io::ErrorKind::NotFound.into())
}

/// Has the browser save something.
pub(crate) fn save(path: &Path, bytes: &[u8]) {
    js::save(&crate::app::file_name(path), bytes);
}

pub(crate) use ask::{NoAnswer, ask};
pub(crate) use page::rest;
pub(crate) use js::{can_copy_pictures, full_screen, go, paste, title};
#[cfg(feature = "browser-tests")]
pub(crate) use seen::look;

pub(crate) fn settings() -> Option<String> {
    js::setting()
}

/// How it looks and the like, which this browser remembers. Nothing of a landscape is in there.
pub(crate) fn keep_settings(mut all: serde_json::Value, keys: &Keys) {
    page(|p| p.keys = keys.clone());
    // who it is, the server says each time
    all["author"] = "".into();
    js::keep_setting(&all.to_string());
}
