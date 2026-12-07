use clap::{Args, Subcommand, ValueEnum};
use std::path::PathBuf;

#[derive(Debug, Args)]
pub struct SkinArgs {
    #[command(subcommand)]
    pub command: SkinCommand,
}

#[derive(Debug, Subcommand)]
pub enum SkinCommand {
    /// Skin families, the materials each draws, their textures (size,
    /// format, flags) and what each alpha channel is for.
    List(SkinListArgs),
    /// Write each texture as PNG plus a UV template into a work folder,
    /// with `skin.json` remembering how to build them back.
    Extract(SkinExtractArgs),
    /// Which PNGs of a work folder changed, with problems found.
    Status(SkinStatusArgs),
    /// Build the changed PNGs into VTF and VMT files in an addon folder.
    Apply(SkinApplyArgs),
    /// Put a picture (PNG, TGA, JPEG, BMP or VTF) in place of one work PNG.
    Replace(SkinReplaceArgs),
    /// Write one work PNG again from the texture it was extracted from.
    Revert(SkinRevertArgs),
}

#[derive(Debug, Args)]
pub struct SkinListArgs {
    /// One .mdl file or a package ref (`pak_dir.vpk:models/props/crate.mdl`).
    pub model: String,
}

#[derive(Debug, Args)]
pub struct SkinExtractArgs {
    /// One .mdl file or a package ref.
    pub model: String,
    /// Work folder to fill (created).
    #[arg(long, short)]
    pub out: PathBuf,
    /// Also extract bump maps and masks, not only base textures.
    #[arg(long)]
    pub all_maps: bool,
    /// Replace PNGs already in the work folder (your edits are lost).
    #[arg(long)]
    pub overwrite: bool,
}

#[derive(Debug, Args)]
pub struct SkinStatusArgs {
    /// Work folder made by `skin extract`.
    pub dir: PathBuf,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum ModeArg {
    /// Keep the original material paths: the folder overrides the stock files as an addon.
    Replace,
    /// Write `<material>_<suffix>` files and leave the originals alone.
    Variant,
}

#[derive(Debug, Args)]
pub struct SkinApplyArgs {
    /// Work folder made by `skin extract`.
    pub dir: PathBuf,
    /// Addon-layout folder to write (`materials/...` inside).
    #[arg(long, short)]
    pub out: PathBuf,
    /// `replace` or `variant`.
    #[arg(long, value_enum, default_value = "replace")]
    pub mode: ModeArg,
    /// Variant name suffix (`a-z`, `0-9`, `_`); `custom` by default.
    #[arg(long)]
    pub suffix: Option<String>,
    /// Write over files in the output folder that `skin apply` did not make.
    #[arg(long)]
    pub force: bool,
}

#[derive(Debug, Args)]
pub struct SkinReplaceArgs {
    /// Work folder made by `skin extract`.
    pub dir: PathBuf,
    /// Work file as listed in `skin.json` (`skin0/body.png`).
    pub file: String,
    /// Picture to use: PNG, TGA, JPEG, BMP or VTF.
    pub image: PathBuf,
}

#[derive(Debug, Args)]
pub struct SkinRevertArgs {
    /// Work folder made by `skin extract`.
    pub dir: PathBuf,
    /// Work file as listed in `skin.json` (`skin0/body.png`).
    pub file: String,
}
