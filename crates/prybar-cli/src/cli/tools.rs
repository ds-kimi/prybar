use clap::Args;
use std::path::PathBuf;

#[derive(Debug, Args)]
pub struct CompileArgs {
    /// .qc files, folders (every .qc inside) or wildcards (`out/*.qc`).
    /// One .qc prints the full studiomdl log; anything more gives a
    /// per-QC report.
    #[arg(required = true)]
    pub inputs: Vec<String>,
    /// Descend into subfolders of folder and wildcard inputs.
    #[arg(long, short)]
    pub recursive: bool,
    /// studiomdl runs at once (default: half the CPU cores).
    #[arg(long, short)]
    pub jobs: Option<usize>,
    /// Put the compiled files in this folder, as `models/...`, and leave
    /// the game folder alone (default: the game folder).
    #[arg(long, short, value_name = "DIR")]
    pub out: Option<PathBuf>,
    /// Put them in a `compiled` folder next to each QC instead.
    #[arg(long, conflicts_with = "out")]
    pub beside_qc: bool,
    /// Configured game name (see `prybar games`).
    #[arg(long, short)]
    pub game: String,
}

#[derive(Debug, Args)]
pub struct ViewArgs {
    pub model: PathBuf,
    /// Configured game name (see `prybar games`).
    #[arg(long, short)]
    pub game: String,
}

#[derive(Debug, Args)]
pub struct PublishArgs {
    /// Item spec JSON: app_id, item_id (update) or none (create), title,
    /// description, tags, visibility, preview, content, change_note.
    #[arg(required_unless_present_any = ["list", "status", "games"])]
    pub spec: Option<PathBuf>,
    /// Workshop game (`garrysmod`, `tf2` or its app id); overrides the
    /// spec's app_id.
    #[arg(long, short)]
    pub game: Option<String>,
    /// Validate only; never contacts Steam.
    #[arg(long)]
    pub dry_run: bool,
    /// List your published items for this game (name or app id) instead.
    #[arg(long, value_name = "GAME", conflicts_with = "spec")]
    pub list: Option<String>,
    /// Check Steam for this game: running, logged in, owns the game.
    #[arg(long, value_name = "GAME", conflicts_with_all = ["spec", "list"])]
    pub status: Option<String>,
    /// List supported Workshop games, which are installed here, and why
    /// the others are not supported.
    #[arg(long, conflicts_with_all = ["spec", "list", "status"])]
    pub games: bool,
}

#[derive(Debug, Args)]
pub struct GamesArgs {
    /// Add games found in Steam libraries.
    #[arg(long)]
    pub detect: bool,
    /// Write the result to the config file.
    #[arg(long)]
    pub save: bool,
}

#[derive(Debug, Args)]
pub struct VersionArgs {
    /// Also check for a newer release (ignores the 24 h cache).
    #[arg(long)]
    pub check: bool,
}
