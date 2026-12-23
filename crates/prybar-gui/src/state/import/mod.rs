//! The Import screen's state: options, the last report, and which of
//! its models the 3D view shows.

mod done;
mod run;
mod shown;
#[cfg(test)]
pub(crate) mod tests;

use std::path::PathBuf;
use std::sync::atomic::Ordering;

use prybar_service::import::ImportReport;

pub use run::import;
use shown::project;
pub use shown::{compiled, showable};

use super::{AppState, Screen};
use crate::textures::Subject;

/// Switches are named so that `false`, the default, is the usual choice.
#[derive(Default)]
pub struct Panel {
    /// A file opened or dropped, on its way into the input field.
    pub given: Option<PathBuf>,
    /// The rarely needed options are unfolded.
    pub more: bool,
    pub compile: bool,
    pub shallow: bool,
    pub flat: bool,
    pub overwrite: bool,
    pub no_materials: bool,
    /// The file is in inches, whatever it says.
    pub source_units: bool,
    pub z_up: bool,
    pub report: Option<ImportReport>,
    /// Why the last import could not run at all.
    pub error: Option<String>,
    /// The full size view was opened from this screen.
    pub full: bool,
    /// Index into the report of the model in the 3D view.
    pub shown: usize,
    /// Counts imports, so the 3D view loads a model compiled again.
    pub runs: u64,
}

/// The fields as typed; empty ones are `None`.
pub struct Request {
    pub input: String,
    pub out: PathBuf,
    pub like: Option<String>,
    pub name: Option<String>,
    pub scale: Option<f64>,
    pub fps: Option<f32>,
}

impl AppState {
    /// The compiled model the Import screen shows in 3D, also at full
    /// size when that was opened from there.
    pub fn imported_shown(&self) -> Option<Subject> {
        let full = self.screen == Screen::ModelPreview && self.import.full;
        if self.screen != Screen::Import && !full {
            return None;
        }
        let report = self.import.report.as_ref()?;
        let path = showable(report, self.import.shown)?.clone();
        Some(Subject {
            path,
            with: project(&report.models[self.import.shown]),
            run: self.import.runs,
        })
    }

    /// Stops this import only: other screens may be running too.
    pub fn cancel_import(&self) {
        self.batch.import.cancel.store(true, Ordering::Relaxed);
    }

    pub fn imported_name(&self) -> Option<&str> {
        let report = self.import.report.as_ref()?;
        report
            .models
            .get(self.import.shown)
            .map(|m| m.modelname.as_str())
    }
}
