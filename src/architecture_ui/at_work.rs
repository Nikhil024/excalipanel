//! Who works on what just now. A shared landscape has them on its server. Those that work on a file of this computer are only known here, see
//! `work_kept.rs`.

use super::App;
use crate::architecture::work::Work;
use crate::work_kept;

impl App {
    /// The sessions of a project that's open, whatever is in front.
    pub(crate) fn work_of(&self, i: usize) -> Vec<Work> {
        let p = &self.projects[i];
        match &p.shared {
            Some(x) => x.beside.work.as_ref().map(|w| w.to_vec()).unwrap_or_default(),
            None => self.data_folder().map(|d| work_kept::read(&d, &p.session.project().id)).unwrap_or_default(),
        }
    }
}
