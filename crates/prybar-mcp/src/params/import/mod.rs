use prybar_service::import::Up;
use prybar_service::model::GltfUnits;
use prybar_service::{Result, ServiceError};
use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ImportArgs {
    /// Files to import. Each item is an absolute path to a `.glb`, `.gltf` or `.blend` file, a folder of them, or a wildcard (`/abs/work/*.glb`). At most 64 items.
    pub inputs: Vec<String>,
    /// Absolute output folder. Each model gets its own project folder at its path relative to its input: `<name>.qc`, SMD, VTA, `materials/`, `import.json`.
    pub out: String,
    /// Also search sub-folders of folder inputs.
    #[serde(default)]
    pub recursive: bool,
    /// Put every model in `<out>/<file name>/` instead of mirroring the source tree.
    #[serde(default)]
    pub flat: bool,
    /// Name of a configured game (see games_list): materials it has are kept, and `compile` builds into it.
    pub game: Option<String>,
    /// Run the game's studiomdl on each project. Needs `game`; writes the MDL into the game folder.
    #[serde(default)]
    pub compile: bool,
    /// Absolute path of a model (`.mdl` or `<package>:<path>.mdl`) to take what glTF cannot hold from (hitboxes, IK, ragdoll, includes, flex rules...), or of a `.qc` to keep as it is (one input only). Use the model you exported from.
    pub like: Option<String>,
    /// `$modelname` below `models/`, e.g. `props/crate.mdl`; one input only. Default: recorded in the file, else the file name.
    pub name: Option<String>,
    /// Unit of the file, over what it says: `meters` or `source` (inches).
    pub units: Option<String>,
    /// Up axis of the file: `y` (default, what glTF says) or `z`.
    pub up: Option<String>,
    /// Extra scale, above 0.
    pub scale: Option<f64>,
    /// Frames per second, when neither the file nor `like` says (default 30).
    pub fps: Option<f32>,
    /// Replace materials the game has, and a QC or VMT in `out` changed by hand. Needs `confirm`.
    #[serde(default)]
    pub overwrite: bool,
    /// Must be `true` with `overwrite`, which loses hand edits. Ask the user first.
    #[serde(default)]
    pub confirm: bool,
    /// Write VMT and VTF files. Default true.
    #[serde(default = "yes")]
    pub materials: bool,
}

fn yes() -> bool {
    true
}

impl ImportArgs {
    /// `units` and `up` as the service's enums; anything else is a usage
    /// error naming the allowed values.
    pub fn units_and_up(&self) -> Result<(Option<GltfUnits>, Up)> {
        let bad = |field: &str, got: &str, want: &str| {
            ServiceError::Usage(format!("{field}: `{got}` is not valid, use {want}"))
        };
        let units = match self.units.as_deref() {
            None => None,
            Some("meters") => Some(GltfUnits::Meters),
            Some("source") => Some(GltfUnits::Source),
            Some(other) => return Err(bad("units", other, "meters or source")),
        };
        let up = match self.up.as_deref() {
            None | Some("y") => Up::Y,
            Some("z") => Up::Z,
            Some(other) => return Err(bad("up", other, "y or z")),
        };
        Ok((units, up))
    }
}
