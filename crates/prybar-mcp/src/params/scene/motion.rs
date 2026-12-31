use schemars::JsonSchema;
use serde::Deserialize;

// Not a doc comment, as for `LookArgs`.
// The sequence over time, seen by one camera that does not move.
#[derive(Debug, Default, Deserialize, JsonSchema)]
pub struct MotionArgs {
    /// Show this many moments (1 to 64) at even times in one picture, each with its time, frame and the events that fire near it. 8 to 16 can be read well.
    pub strip: Option<u32>,
    /// Second to start at, for a strip, trail or GIF of a part.
    pub from: Option<f32>,
    /// Second to end at.
    pub till: Option<f32>,
    /// Draw the paths of these bones, attachments or `marks`, with ticks at even times: far apart is fast. On the exact views (`quad` when `views` is empty), or on every cell of a strip. `report.trails` has places and speeds.
    #[serde(default)]
    pub trails: Vec<String>,
    /// Another sequence of the model, shown in the row above at the same times.
    pub compare: Option<String>,
    /// Absolute path of an animated GIF to write as well, for people to look at.
    pub gif: Option<String>,
}
