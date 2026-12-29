//! What's known about objects and connections besides their names: technologies, tags, teams and links.

use super::App;
use crate::architecture::{Id, Kind};
use egui::Ui;

impl App {
    /// A part of the side, for one or more objects, or for one or more connections.
    pub(super) fn knowledge(&mut self, _ui: &mut Ui, _kind: Kind, _ids: &[Id]) {}
}
