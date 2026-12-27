//! The Export screen's state: glTF options, the last render, the last
//! dependency list and bundle.

mod done;
mod input;
mod run;

use std::path::PathBuf;
use std::sync::Arc;

use prybar_service::deps::{BundleReport, DepsReport};

/// One finished render, kept so the screen can show it and list what
/// was drawn as the missing-material checker.
pub struct Shot {
    pub image: Arc<gpui::Image>,
    pub file: PathBuf,
    pub triangles: usize,
    pub missing: Vec<String>,
}

/// Switches are named so that `false`, the default, is the usual choice.
#[derive(Default)]
pub struct Panel {
    /// `.gltf` + `.bin` instead of one `.glb`.
    pub text: bool,
    /// Inches, for people who bring the model back into Source.
    pub source_units: bool,
    pub lods: bool,
    /// The collision model as a mesh, which hides the model in viewers.
    pub physics: bool,
    pub no_animations: bool,
    /// Skip `$includemodel` sequences (merged in by default).
    pub no_includes: bool,
    /// Four views on one image instead of a single one.
    pub sheet: bool,
    /// Leave out files the game already ships.
    pub skip_game: bool,
    /// Bundle over an existing output.
    pub overwrite: bool,
    pub shot: Option<Shot>,
    pub deps: Option<DepsReport>,
    pub bundled: Option<BundleReport>,
    /// The input `deps` and `bundled` are about, and the model of `shot`.
    about: (Option<String>, Option<String>),
}

/// Job labels, also what the buttons check to wait.
pub const RENDER: &str = "Render PNG";
pub const DEPS: &str = "Dependencies";
pub const BUNDLE: &str = "Bundle";
