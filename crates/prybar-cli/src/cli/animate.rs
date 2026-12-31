use super::{LookArgs, MotionArgs};
use clap::{Args, Subcommand};
use std::path::PathBuf;

#[derive(Debug, Args)]
pub struct AnimateArgs {
    #[command(subcommand)]
    pub command: AnimateCommand,
}

#[derive(Debug, Subcommand)]
pub enum AnimateCommand {
    /// Describe what a model has to animate: bones with place, axes and
    /// likely role, arms and legs, loose parts that go together (what to
    /// put in `follow`), hinges and slides, sequences with their events.
    Rig(AnimateRigArgs),
    /// Make the sequences the specs describe and write the model with it as
    /// a studiomdl project; `--compile` runs studiomdl on it.
    Make(AnimateMakeArgs),
    /// Draw what a spec makes, without writing or compiling a model: a
    /// strip of 12 moments unless `--strip` or `--trail` says otherwise.
    Preview(Box<AnimatePreviewArgs>),
    /// Read an animation back as a table: which part moves when and how
    /// far, who holds what, pauses, events. Look at two or three real ones
    /// before writing a spec, and at your own after.
    Beats(AnimateBeatsArgs),
    /// Look for what is likely wrong in a model's sequences: jumps, loops
    /// with a gap, sliding feet, lost grips. `preview` and `make` do the same
    /// for a spec, under `checks`.
    Check(AnimateCheckArgs),
    /// Print the format of a spec with an example of every block.
    Schema,
}

#[derive(Debug, Args)]
pub struct AnimateRigArgs {
    /// One .mdl file or a package ref (`pak_dir.vpk:models/props/crate.mdl`).
    pub model: String,
    /// Sequence name or index to place the bones as in; bind pose by default.
    #[arg(long)]
    pub sequence: Option<String>,
    /// Frame of the sequence.
    #[arg(long, default_value_t = 0.0, requires = "sequence")]
    pub frame: f32,
    /// Leave out the sequences of the model's `$includemodel` files.
    #[arg(long)]
    pub no_includes: bool,
}

#[derive(Debug, Args)]
pub struct AnimatePreviewArgs {
    /// Spec, a JSON file (see `prybar animate schema`).
    pub spec: PathBuf,
    /// Model to animate (.mdl or `package:path.mdl`). `--compare` takes one
    /// of its sequences as they are, also the one the spec replaces.
    #[arg(long)]
    pub like: String,
    /// PNG file to write; parent folders are created.
    #[arg(long, short)]
    pub out: PathBuf,
    #[command(flatten)]
    pub look: LookArgs,
    #[command(flatten)]
    pub motion: MotionArgs,
}

#[derive(Debug, Args)]
pub struct AnimateBeatsArgs {
    /// One .mdl file or a package ref (`pak_dir.vpk:models/props/crate.mdl`).
    pub model: String,
    /// Sequence name or index.
    #[arg(long, required_unless_present = "spec")]
    pub sequence: Option<String>,
    /// A spec instead: what it makes of the model.
    #[arg(long, conflicts_with = "sequence")]
    pub spec: Option<PathBuf>,
}

#[derive(Debug, Args)]
pub struct AnimateCheckArgs {
    /// One .mdl file or a package ref (`pak_dir.vpk:models/props/crate.mdl`).
    pub model: String,
    /// Sequence name or index; by default all, and only those with findings
    /// are listed.
    #[arg(long)]
    pub sequence: Option<String>,
}

#[derive(Debug, Args)]
pub struct AnimateMakeArgs {
    /// Specs, JSON files (see `prybar animate schema`): one sequence each,
    /// all put into the one model.
    #[arg(required = true)]
    pub specs: Vec<PathBuf>,
    /// Model to animate (.mdl or `package:path.mdl`). A sequence of the
    /// spec's name is replaced, everything else stays.
    #[arg(long)]
    pub like: String,
    /// Output folder; the project goes to `<out>/<model name>/`.
    #[arg(long, short, required_unless_present = "check_only")]
    pub out: Option<PathBuf>,
    /// Run the game's studiomdl on the project.
    #[arg(long, requires = "game", conflicts_with = "check_only")]
    pub compile: bool,
    /// Configured game `--compile` is for.
    #[arg(long, short, requires = "compile")]
    pub game: Option<String>,
    /// Write nothing: only report the sequence, its QC lines and warnings.
    #[arg(long)]
    pub check_only: bool,
    /// Also write the model with its sequences as .glb, for Blender.
    #[arg(long)]
    pub glb: bool,
    /// Replace a QC in the output folder that was changed by hand, or that
    /// has sequences of an earlier run which this one does not make.
    #[arg(long)]
    pub overwrite: bool,
}
