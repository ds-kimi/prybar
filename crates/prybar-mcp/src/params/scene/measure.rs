use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Debug, Deserialize, JsonSchema)]
pub struct MeasureArgs {
    /// One model: an absolute path to a `.mdl` file, or `<absolute package path>:<inner path>` for a model inside a VPK/GMA/APK/HFS package.
    pub model: String,
    /// Positions to list: `attachments`, `origin`, `bones`, `hitboxes`, `hull`, `eye`, `illum` or `all`. Attachments and origin when the call asks for nothing.
    #[serde(default)]
    pub show: Vec<String>,
    /// Points to check, each `[name=]x,y,z[:aim][@bone]` in model units, e.g. `muzzle=25.1,0.98,4.6:+x`. `:aim` is the side its forward axis points to (`:+x`); without it, it is turned like the attachment of that name, or like the model. Returns the nearest surface, the place relative to the bone, the offset from the model's attachment of that name, and the `$attachment` QC line. At most 64.
    #[serde(default)]
    pub points: Vec<String>,
    /// Spots of exact views to look up, each `<view>:<across>,<up>` in the units of that view's ruler, e.g. `+x:1.05,4.3` (y 1.05, z 4.3 seen from +x; always the axis value itself, also where the ruler runs backwards). Returns every surface along the line of sight, nearest first, up to 24. At most 64.
    #[serde(default)]
    pub probes: Vec<String>,
    /// Find round openings (muzzles, pipes, sockets) facing `+x`, `-x`, `+y`, `-y`, `top`, `bottom`, or along the forward axis of an attachment. Returns center, radius, tilt of the rim, depth, bone and material.
    pub openings: Option<String>,
    /// List the openings closest to this first: `x,y,z`, or a point, attachment, `origin` or bone by name.
    pub focus: Option<String>,
    /// Body group choices as `<part>=<choice>` strings, each side a name or an index. Parts not listed use choice 0.
    #[serde(default)]
    pub bodygroups: Vec<String>,
    /// LOD index. Default 0.
    pub lod: Option<usize>,
    /// Sequence name or index to pose the model with; bind pose when omitted.
    pub sequence: Option<String>,
    /// Frame of the sequence (fractional, clamped to its range). Default 0.
    pub frame: Option<f32>,
    /// Look for a `sequence` the model lacks in its `$includemodel` files. Default true.
    #[serde(default = "crate::params::yes")]
    pub with_includes: bool,
}
