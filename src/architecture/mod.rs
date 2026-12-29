//! Architecture projects: a C4 model of a landscape and the diagrams that show it.
//!
//! What's here is plain data and has no interface. `docs/architecture/contract.md` tells the rules.

mod arrange;
mod boundary;
mod c4_mermaid;
mod change;
mod combine;
mod command;
pub mod context;
mod data;
mod dependencies;
mod exchange;
mod file;
pub mod flow_text;
pub mod flows;
mod graph;
mod icepanel;
mod import;
pub mod history;
pub mod inventory;
pub mod links;
pub mod locks;
mod lower;
pub mod markdown;
pub mod merge;
pub mod mirror;
pub mod overlay;
pub mod picture;
pub mod report;
pub mod report_pdf;
pub mod proposal;
mod run;
mod scene;
pub mod search;
pub mod shared;
mod schedule;
mod session;
mod sketch;
mod tables;
pub mod talk;
pub mod technologies;
pub mod tools;
mod usage;

pub use arrange::*;
pub use boundary::*;
pub use c4_mermaid::*;
pub use change::*;
use change::remap_elements;
pub use combine::*;
pub use command::*;
pub use data::*;
pub use dependencies::*;
pub use exchange::*;
pub use file::*;
pub use graph::*;
pub use icepanel::*;
pub use import::*;
pub use lower::*;
pub use run::*;
pub use schedule::*;
pub use session::*;
use session::proposed;
pub use sketch::*;
pub use tables::*;
pub use usage::*;
pub mod view {
    pub use super::scene::*;
}
