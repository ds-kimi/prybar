use prybar_service::model::{ExportFormat, GltfUnits};
use prybar_service::ServiceError;
use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Debug, Deserialize, JsonSchema)]
pub struct InspectArgs {
    /// Absolute path of one `.mdl` file, or `<absolute package path>:<inner path>` for a model inside a VPK/GMA/APK/HFS package.
    pub model: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct DecompileArgs {
    /// Models to decompile. Each item is an absolute path to a `.mdl` file, a folder, a package (`.vpk`, `.gma`, `.apk`, `.hfs`), or `<package>:<inner path>`. `*` and `?` wildcards are allowed in the file name or inner path. At most 64 items.
    pub inputs: Vec<String>,
    /// Absolute output folder. Each model gets its own sub-folder holding the QC, SMD, VTA and VRD files, placed at the model's path relative to its input (folder, wildcard base or package prefix), so the source tree is mirrored.
    pub out: String,
    /// Also search sub-folders of folder or package inputs.
    #[serde(default)]
    pub recursive: bool,
    /// Write one `.qci` include per QC section instead of a single QC file.
    #[serde(default)]
    pub split_qc: bool,
    /// Put every model in `<out>/<model name>/` instead of mirroring the source tree. Same-named models then get a `_2`, `_3`... suffix and a warning.
    #[serde(default)]
    pub flat: bool,
    /// Also decompile the models named by `$includemodel` (shared `*_animations.mdl`, `*_gestures.mdl`...), once each; they are listed with `included_from`. Default true.
    #[serde(default = "yes")]
    pub with_includes: bool,
}

fn yes() -> bool {
    true
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ExportArgs {
    /// Models to export. Each item is an absolute path to a `.mdl` file, a folder, a package (`.vpk`, `.gma`, `.apk`, `.hfs`), or `<package>:<inner path>`. `*` and `?` wildcards are allowed in the file name or inner path. At most 64 items.
    pub inputs: Vec<String>,
    /// Absolute folder searched before the model's own tree and the games, e.g. the `out` of apply_skins: previews or lists files that are not packed yet (origin `override`).
    pub with: Option<String>,
    /// Absolute output folder. Each model gets its own sub-folder at its path relative to its input (the source tree is mirrored) holding `<name>.glb`, or `<name>.gltf` and `<name>.bin`.
    pub out: String,
    /// Also search sub-folders of folder or package inputs.
    #[serde(default)]
    pub recursive: bool,
    /// Put every model in `<out>/<model name>/` instead of mirroring the source tree.
    #[serde(default)]
    pub flat: bool,
    /// `glb` (default, one file, textures embedded) or `gltf` (JSON plus a `.bin`).
    pub format: Option<String>,
    /// `meters` (default, Y up, for Blender and viewers) or `source` (inches, for re-importing into Source tools).
    pub units: Option<String>,
    /// Also write every LOD as sibling nodes named `<choice>/lodN`; default is LOD 0 only.
    #[serde(default)]
    pub lods: bool,
    /// Write sequences as animations. Default true; false gives a static model and a smaller file.
    #[serde(default = "yes")]
    pub animations: bool,
    /// Also write delta (additive) sequences, which are skipped by default with a note.
    #[serde(default)]
    pub all_sequences: bool,
    /// Also write the collision model, as a mesh named `collision`. It covers the model in most viewers, so the default is false.
    #[serde(default)]
    pub physics: bool,
    /// Merge the sequences of the models named by `$includemodel` (a player model's shared `m_anm`/`f_anm`/`z_anm` animations), bones matched by name; listed per model in `included` as `{path, sequences}` (sequences added). Default true.
    #[serde(default = "yes")]
    pub with_includes: bool,
}

impl ExportArgs {
    /// `format` and `units` as the service's enums; anything else is a
    /// usage error naming the allowed values.
    pub fn format_and_units(&self) -> prybar_service::Result<(ExportFormat, GltfUnits)> {
        let bad = |field: &str, got: &str, want: &str| {
            ServiceError::Usage(format!("{field}: `{got}` is not valid, use {want}"))
        };
        let format = match self.format.as_deref().unwrap_or("glb") {
            "glb" => ExportFormat::Glb,
            "gltf" => ExportFormat::Gltf,
            other => return Err(bad("format", other, "glb or gltf")),
        };
        let units = match self.units.as_deref().unwrap_or("meters") {
            "meters" => GltfUnits::Meters,
            "source" => GltfUnits::Source,
            other => return Err(bad("units", other, "meters or source")),
        };
        Ok((format, units))
    }
}
