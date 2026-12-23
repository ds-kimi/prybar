//! The Import screen's state: options, the last report, and which of
//! its models the 3D view shows.

mod done;
mod run;
#[cfg(test)]
pub(crate) mod tests;

use std::path::PathBuf;
use std::sync::atomic::Ordering;

use prybar_service::import::{ImportReport, ImportedModel};

pub use run::import;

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

/// The compiled model in the game, when there is one.
pub fn compiled(m: &ImportedModel) -> Option<&PathBuf> {
    m.compile.as_ref()?.mdl.as_ref()
}

impl AppState {
    /// The compiled model the Import screen shows in 3D, also at full
    /// size when that was opened from there.
    pub fn imported_shown(&self) -> Option<Subject> {
        let full = self.screen == Screen::ModelPreview;
        let from_import = full && self.history.last() == Some(&Screen::Import);
        if self.screen != Screen::Import && !from_import {
            return None;
        }
        let model = self.import.report.as_ref()?.models.get(self.import.shown)?;
        Some(Subject {
            path: compiled(model)?.clone(),
            with: Some(model.out_dir.clone()),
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
