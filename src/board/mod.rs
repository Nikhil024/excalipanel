//! Boards: free drawings that live on a server, and that several people draw on at the same time. `docs/architecture/boards.md` tells what they
//! can do. What's in here first has nothing to do with the screen or the network, and is used by the server too.

pub mod join;
pub mod mirror;
pub mod order;
pub mod reference;
pub mod steps;

/// Has the marks of a landscape's diagrams not be there, as nothing on a board is taken for what's in a model.
pub fn loosen(scene: &mut crate::model::Scene) {
    crate::architecture_ui::loosen(scene, |_| false);
}
