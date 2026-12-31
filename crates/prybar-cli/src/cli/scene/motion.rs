use clap::Args;
use std::path::PathBuf;

/// The sequence over time, seen by one camera that does not move.
#[derive(Debug, Args)]
pub struct MotionArgs {
    /// Show this many moments (1 to 64) at even times in one picture, each with its time, frame and the events that fire near it.
    #[arg(long)]
    pub strip: Option<u32>,
    /// Second to start at.
    #[arg(long)]
    pub from: Option<f32>,
    /// Second to end at.
    #[arg(long)]
    pub till: Option<f32>,
    /// Draw the path of a bone, attachment or `--mark` by name, with ticks at even times: far apart is fast. On the exact views (`--view quad` when none is given), or on every cell of a strip. `report.trails` has places and speeds. Repeat for several.
    #[arg(long)]
    pub trail: Vec<String>,
    /// Another sequence of the model, shown above this one at the same times.
    #[arg(long)]
    pub compare: Option<String>,
    /// Also write the motion as an animated GIF, for people.
    #[arg(long)]
    pub gif: Option<PathBuf>,
}
