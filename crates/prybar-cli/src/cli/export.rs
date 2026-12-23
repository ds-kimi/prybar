use clap::{Args, ValueEnum};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum FormatArg {
    /// One binary file with textures embedded.
    Glb,
    /// `.gltf` JSON plus a `.bin` next to it.
    Gltf,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum UnitsArg {
    /// Meters, Y up: Blender, three.js, Windows 3D Viewer.
    Meters,
    /// Source inches, Y up: for re-importing into Source tools.
    Source,
}

#[derive(Debug, Args)]
pub struct ExportArgs {
    /// .mdl files, folders, wildcards (`models/*.mdl`) or package refs
    /// (`pak_dir.vpk:models/props`, `addon.gma:models/*.mdl`, or `addon.gma`
    /// for every model in it).
    #[arg(required = true)]
    pub inputs: Vec<String>,
    /// Folder searched before the model's tree and the games, e.g. the
    /// output of `skin apply`, to preview files that are not packed yet.
    #[arg(long)]
    pub with: Option<PathBuf>,
    /// Output folder; each model gets its own subfolder at its path
    /// relative to the input holding `<name>.glb` (or `.gltf` + `.bin`).
    #[arg(long, short)]
    pub out: PathBuf,
    /// Descend into subfolders of folder and wildcard inputs.
    #[arg(long, short)]
    pub recursive: bool,
    /// One `<out>/<model name>/` per model instead of the mirrored tree.
    #[arg(long)]
    pub flat: bool,
    /// File format.
    #[arg(long, value_enum, default_value = "glb")]
    pub format: FormatArg,
    /// Unit scale of the root node.
    #[arg(long, value_enum, default_value = "meters")]
    pub units: UnitsArg,
    /// Also write every LOD (siblings named `<choice>/lodN`), not only LOD 0.
    #[arg(long)]
    pub lods: bool,
    /// Leave sequences (animations) out.
    #[arg(long)]
    pub no_animations: bool,
    /// Keep delta (additive) sequences, which are skipped by default.
    #[arg(long)]
    pub all_sequences: bool,
    /// Also write the collision model, as a mesh named `collision`. It
    /// covers the model in most viewers, so it is left out by default.
    #[arg(long)]
    pub physics: bool,
    /// Skip the sequences of `$includemodel` files (a player model's
    /// shared `m_anm`/`f_anm`/`z_anm` animations), merged in by default.
    #[arg(long)]
    pub no_includes: bool,
}
