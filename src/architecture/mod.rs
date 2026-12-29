//! Architecture projects: a C4 model of a landscape and the diagrams that show it.
//!
//! What's here is plain data and has no interface. `docs/architecture/contract.md` tells the rules.

mod command;
mod data;
mod file;
pub mod flow_text;
pub mod flows;
mod graph;
mod run;
mod scene;
mod session;

pub use command::*;
pub use data::*;
pub use file::*;
pub use graph::*;
pub use run::*;
pub use session::*;
pub mod view {
    pub use super::scene::*;
}
