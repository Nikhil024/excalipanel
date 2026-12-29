//! Architecture projects: a C4 model of a landscape and the diagrams that show it.
//!
//! What's here is plain data and has no interface. `docs/architecture/contract.md` tells the rules.

mod command;
mod data;
mod file;
mod graph;
pub mod inventory;
pub mod links;
pub mod markdown;
mod run;
mod scene;
mod session;
pub mod technologies;

pub use command::*;
pub use data::*;
pub use file::*;
pub use graph::*;
pub use run::*;
pub use session::*;
pub mod view {
    pub use super::scene::*;
}
