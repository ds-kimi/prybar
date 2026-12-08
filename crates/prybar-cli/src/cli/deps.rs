use clap::Args;
use std::path::PathBuf;

#[derive(Debug, Args)]
pub struct DepsArgs {
    /// Models: `.mdl` files, folders, wildcards, `pak_dir.vpk:models/props/crate.mdl`, or `addon.gma` for every model in it.
    #[arg(required = true)]
    pub inputs: Vec<String>,
    /// Also search sub-folders of folder or package inputs.
    #[arg(long, short)]
    pub recursive: bool,
    /// Search only this configured game after the model's own tree (see `prybar games`); default is every configured game.
    #[arg(long, short)]
    pub game: Option<String>,
    /// Folder searched before the model's tree and the games, e.g. the
    /// output of `skin apply`, to list files that are not packed yet.
    #[arg(long)]
    pub with: Option<PathBuf>,
}

#[derive(Debug, Args)]
pub struct BundleArgs {
    /// Models, as for `deps`.
    #[arg(required = true)]
    pub inputs: Vec<String>,
    /// A folder (game layout), or a `.gma` / `.vpk` file to pack.
    #[arg(long, short)]
    pub out: PathBuf,
    /// Also search sub-folders of folder or package inputs.
    #[arg(long, short)]
    pub recursive: bool,
    /// Search only this configured game after the model's own tree.
    #[arg(long, short)]
    pub game: Option<String>,
    /// Leave out files that come from a game folder or its VPKs.
    #[arg(long)]
    pub skip_game: bool,
    /// Write over an existing file, or merge into a folder that is not empty.
    #[arg(long)]
    pub overwrite: bool,
    /// Exit 0 even when some needed files were not found.
    #[arg(long)]
    pub allow_missing: bool,
    /// Folder searched first, e.g. the output of `skin apply`: its files
    /// go into the bundle in place of the originals.
    #[arg(long)]
    pub with: Option<PathBuf>,
}
