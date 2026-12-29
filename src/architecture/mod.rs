//! Architecture projects: a C4 model of a landscape and the diagrams that show it.
//!
//! What's here is plain data and has no interface. `docs/architecture/contract.md` tells the rules.

mod boundary;
mod change;
mod combine;
mod command;
mod data;
mod dependencies;
mod file;
mod graph;
mod lower;
mod run;
mod scene;
mod session;
mod usage;

pub use boundary::*;
pub use change::*;
pub use combine::*;
pub use command::*;
pub use data::*;
pub use dependencies::*;
pub use file::*;
pub use graph::*;
pub use lower::*;
pub use run::*;
pub use session::*;
pub use usage::*;
pub mod view {
    pub use super::scene::*;
}
