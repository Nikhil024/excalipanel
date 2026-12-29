//! Architecture projects: a C4 model of a landscape and the diagrams that show it.
//!
//! What's here is plain data and has no interface. `docs/architecture/contract.md` tells the rules.

mod boundary;
mod change;
mod combine;
mod command;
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
mod lower;
pub mod markdown;
pub mod merge;
pub mod overlay;
pub mod picture;
pub mod report;
pub mod report_pdf;
mod run;
mod scene;
pub mod search;
mod schedule;
mod session;
mod sketch;
mod tables;
pub mod technologies;
mod usage;

pub use boundary::*;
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
pub use sketch::*;
pub use tables::*;
pub use usage::*;
pub mod view {
    pub use super::scene::*;
}
