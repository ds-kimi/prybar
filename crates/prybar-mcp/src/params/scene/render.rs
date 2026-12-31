use super::{LookArgs, MotionArgs};
use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Debug, Deserialize, JsonSchema)]
pub struct RenderArgs {
    /// One model: an absolute path to a `.mdl` file, or `<absolute package path>:<inner path>` for a model inside a VPK/GMA/APK/HFS package. Materials are searched in the model's own tree or package, then in the games from `games`.
    pub model: String,
    /// Absolute path of the PNG to write (parent folders are created, an existing file is overwritten). Required unless `inline` is true.
    pub out: Option<String>,
    /// Also return the picture as image content so you can look at it. Needs `size` of 2048 or less.
    #[serde(default)]
    pub inline: bool,
    /// Sequence name or index to pose the model with; bind pose when omitted.
    pub sequence: Option<String>,
    /// Frame of the sequence (fractional, clamped to its range). Default 0. Not with `strip`.
    pub frame: Option<f32>,
    /// Views around the model, 1 to 16, laid out as one contact sheet (yaw step 360/grid, starting at `yaw`). Default 1.
    pub grid: Option<u32>,
    #[serde(flatten)]
    pub look: LookArgs,
    #[serde(flatten)]
    pub motion: MotionArgs,
}
