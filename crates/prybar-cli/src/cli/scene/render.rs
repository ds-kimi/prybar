use super::{LookArgs, MotionArgs};
use clap::Args;
use std::path::PathBuf;

#[derive(Debug, Args)]
pub struct RenderArgs {
    /// One .mdl file or a package ref (`pak_dir.vpk:models/props/crate.mdl`).
    pub model: String,
    /// PNG file to write; parent folders are created.
    #[arg(long, short)]
    pub out: PathBuf,
    /// Sequence name or index to pose the model with; bind pose by default.
    #[arg(long)]
    pub sequence: Option<String>,
    /// Frame of the sequence (fractional, clamped to its range).
    #[arg(
        long,
        default_value_t = 0.0,
        allow_negative_numbers = true,
        conflicts_with = "strip"
    )]
    pub frame: f32,
    /// Views around the model (1 to 16) as one contact sheet.
    #[arg(long, default_value_t = 1)]
    pub grid: u32,
    #[command(flatten)]
    pub look: LookArgs,
    #[command(flatten)]
    pub motion: MotionArgs,
}
