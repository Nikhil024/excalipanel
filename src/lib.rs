//! A native port of Excalidraw, for Windows and Linux. In a browser it runs as well, with what's in `web` for what a page can't do.

// files are nothing there that would have to be closed
#![cfg_attr(target_arch = "wasm32", allow(clippy::drop_non_drop))]

/// Whether it runs in a browser, where some things can't be. What of those would be shown asks this.
pub const IN_A_PAGE: bool = cfg!(target_arch = "wasm32");

pub mod agent;
pub mod ai;
#[cfg(not(any(windows, target_arch = "wasm32")))]
#[path = "linux/alt.rs"]
pub mod alt;
pub mod app;
#[cfg(not(any(windows, target_arch = "wasm32")))]
#[path = "linux/appimage.rs"]
pub mod appimage;
pub mod architecture;
pub mod architecture_ui;
pub mod board;
pub mod browse;
pub mod canvas;
pub mod chart;
pub mod chart_window;
pub mod color;
pub mod commands;
pub mod numbers;
pub mod crop;
pub mod find;
pub mod pick;
pub mod connect;
pub mod describe;
pub mod diagram;
pub mod editor;
pub mod elbow;
pub mod embed;
pub mod export;
pub mod export_window;
pub mod hyperlink;
pub mod files;
pub mod folder;
pub mod fill;
pub mod font_window;
pub mod fonts;
pub mod flowchart;
pub mod freehand;
pub mod geom;
pub mod home;
pub mod icons;
pub mod identity;
pub mod keys;
pub mod lang;
pub mod layout;
pub mod library;
pub mod link;
#[cfg(not(target_arch = "wasm32"))]
pub mod mcp;
pub mod memory_tools;
pub mod mermaid;
pub mod minimap;
pub mod model;
pub mod model_tools;
pub mod note;
pub mod originals;
pub mod pdf;
pub mod pptx;
pub mod preferences;
pub mod present;
pub mod raster;
pub mod recognize;
pub mod rough;
#[cfg_attr(not(any(windows, target_arch = "wasm32")), path = "linux/secret.rs")]
#[cfg_attr(target_arch = "wasm32", path = "web/secret.rs")]
pub mod secret;
#[cfg(windows)]
pub mod savewindow;
pub mod shape;
pub mod shared;
pub mod side;
#[cfg(not(target_arch = "wasm32"))]
#[cfg_attr(not(windows), path = "linux/single.rs")]
pub mod single;
pub mod snapping;
pub mod text;
pub mod trail;
pub mod typing;
pub mod ui;
pub mod update;
#[cfg(target_arch = "wasm32")]
pub mod web;
#[cfg_attr(not(windows), path = "linux/window.rs")]
pub mod window;
pub mod work_kept;
pub mod convert;
pub mod pie;
