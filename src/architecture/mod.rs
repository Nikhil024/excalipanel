//! Architecture projects: a C4 model of a landscape and the diagrams that show it.
//!
//! What's here is plain data and has no interface. `docs/architecture/contract.md` tells the rules.

mod command;
mod data;
mod file;

pub use command::*;
pub use data::*;
pub use file::*;
