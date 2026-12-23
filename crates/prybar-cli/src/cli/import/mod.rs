use super::UnitsArg;
use clap::{Args, ValueEnum};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum UpArg {
    /// What glTF says and exporters write.
    Y,
    /// For files from tools that skip the conversion.
    Z,
}

#[derive(Debug, Args)]
pub struct ImportArgs {
    /// .glb, .gltf or .blend files, folders or wildcards (`work/*.glb`).
    /// A .blend needs Blender installed (config `blender` or
    /// PRYBAR_BLENDER when it is not found).
    #[arg(required = true)]
    pub inputs: Vec<String>,
    /// Output folder; each model gets its own project folder at its path
    /// relative to the input: QC, SMD, VTA, `materials/`, `import.json`.
    /// SMD, VTA and VTF files there are written again each time.
    #[arg(long, short)]
    pub out: PathBuf,
    /// Descend into subfolders of folder and wildcard inputs.
    #[arg(long, short)]
    pub recursive: bool,
    /// One `<out>/<file name>/` per model instead of the mirrored tree.
    #[arg(long)]
    pub flat: bool,
    /// Configured game whose materials are kept and that `--compile` is
    /// for.
    #[arg(long, short)]
    pub game: Option<String>,
    /// Run the game's studiomdl on each project.
    #[arg(long, requires = "game")]
    pub compile: bool,
    /// Model (.mdl or `package:path.mdl`) to take what glTF cannot hold
    /// from (hitboxes, IK, ragdoll, includes...), or a .qc to keep as is.
    #[arg(long)]
    pub like: Option<String>,
    /// `$modelname` below `models/`, e.g. `props/crate.mdl`; one input
    /// only. Default: recorded in the file, else the file name.
    #[arg(long)]
    pub name: Option<String>,
    /// Unit of the file, over what it says.
    #[arg(long, value_enum)]
    pub units: Option<UnitsArg>,
    /// Up axis of the file.
    #[arg(long, value_enum, default_value = "y")]
    pub up: UpArg,
    /// Extra scale, above 0.
    #[arg(long)]
    pub scale: Option<f64>,
    /// Frames per second, when neither the file nor `--like` says
    /// (default 30).
    #[arg(long)]
    pub fps: Option<f32>,
    /// Replace materials the game has, and a QC or VMT changed by hand.
    #[arg(long)]
    pub overwrite: bool,
    /// Write no VMT or VTF files.
    #[arg(long)]
    pub no_materials: bool,
}
