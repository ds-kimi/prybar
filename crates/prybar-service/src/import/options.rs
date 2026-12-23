use super::{Compiled, Up, Usage, WrittenMaterial, WrittenTexture};
use crate::model::{include_path, Failure, GltfUnits};
use serde::Serialize;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

#[derive(Debug, Clone, Default)]
pub struct ImportOptions {
    /// Projects land in `<out>/<path relative to the input root>/`.
    pub out: PathBuf,
    pub recursive: bool,
    /// `<out>/<file name>/` for every model instead of the mirrored tree.
    pub flat: bool,
    /// The configured game whose materials are kept, and that `compile`
    /// is for. `None` looks for materials in every configured game.
    pub game: Option<String>,
    /// Run the game's studiomdl on the project.
    pub compile: bool,
    /// A model (`.mdl`, or one in a package) to take what glTF cannot
    /// hold from, or a `.qc` to keep as it is.
    pub like: Option<String>,
    /// `$modelname`, below `models/`. For one input only.
    pub name: Option<String>,
    /// Unit of the file, over what it says.
    pub units: Option<GltfUnits>,
    pub up: Up,
    /// Extra scale.
    pub scale: Option<f64>,
    /// Frames per second, when neither the file nor `like` says.
    pub fps: Option<f32>,
    /// Write materials the game has, and a QC or VMT changed by hand.
    pub overwrite: bool,
    pub no_materials: bool,
    /// Set by a GUI cancel: models not started yet fail as "cancelled",
    /// running tools are stopped.
    pub cancel: Option<Arc<AtomicBool>>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ImportedModel {
    pub input: String,
    /// The project folder.
    pub out_dir: PathBuf,
    pub qc: PathBuf,
    /// `$modelname`, below `models/`.
    pub modelname: String,
    /// QC, SMD, VTA and VRD files written; materials are listed apart.
    pub files: usize,
    /// What may not be what the author wants.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
    /// What was changed to fit Source.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub fixes: Vec<String>,
    /// What was left as it was on purpose.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
    /// Name of each skin family, when there are several.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub skins: Vec<String>,
    /// How close the model is to each studiomdl limit.
    pub limits: Vec<Usage>,
    pub materials: Vec<WrittenMaterial>,
    pub textures: Vec<WrittenTexture>,
    /// How studiomdl did, when it was asked for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compile: Option<Compiled>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct ImportReport {
    pub models: Vec<ImportedModel>,
    pub failures: Vec<Failure>,
    /// Renamed output folders, files named twice, models of one name.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
}

/// Warns of models that would compile over each other.
pub fn same_name(report: &mut ImportReport) {
    let mut first: HashMap<String, &str> = HashMap::new();
    for model in &report.models {
        let path = include_path(&model.modelname);
        if let Some(other) = first.get(&path) {
            let who = format!("{other} and {}", model.input);
            let w = format!("{who} are both {path}: in the game the last one compiled wins");
            report.warnings.push(w);
            continue;
        }
        first.insert(path, &model.input);
    }
}
