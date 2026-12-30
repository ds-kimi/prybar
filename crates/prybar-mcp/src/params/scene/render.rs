use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Debug, Deserialize, JsonSchema)]
pub struct RenderArgs {
    /// One model: an absolute path to a `.mdl` file, or `<absolute package path>:<inner path>` for a model inside a VPK/GMA/APK/HFS package. Materials are searched in the model's own tree or package, then in the games from `games`.
    pub model: String,
    /// Absolute folder searched before the model's own tree and the games, e.g. the `out` of apply_skins: previews or lists files that are not packed yet (origin `override`).
    pub with: Option<String>,
    /// Absolute path of the PNG to write (parent folders are created, an existing file is overwritten). Required unless `inline` is true.
    pub out: Option<String>,
    /// Also return the picture as image content so you can look at it. Needs `size` of 2048 or less.
    #[serde(default)]
    pub inline: bool,
    /// Image side in pixels, 16 to 4096. Default 1024.
    pub size: Option<u32>,
    /// Camera angle in degrees. 0 looks at the front of a Half-Life 2 character (its face looks down -Y); positive moves the camera toward the model's left. Default 35.
    pub yaw: Option<f32>,
    /// Degrees above the ground, within 89. Default 15.
    pub pitch: Option<f32>,
    /// Body group choices as `<part>=<choice>` strings, each side a name or an index (see inspect_model). Parts not listed use choice 0.
    #[serde(default)]
    pub bodygroups: Vec<String>,
    /// Skin family index. Default 0.
    pub skin: Option<usize>,
    /// LOD index; falls back to LOD 0 where a part has fewer. Default 0.
    pub lod: Option<usize>,
    /// Sequence name or index to pose the model with; bind pose when omitted.
    pub sequence: Option<String>,
    /// Frame of the sequence (fractional, clamped to its range). Default 0.
    pub frame: Option<f32>,
    /// Look for a `sequence` the model lacks in its `$includemodel` files, where a player model keeps its animations (e.g. `idle_all_01`, `run_all_01`). Default true.
    #[serde(default = "crate::params::yes")]
    pub with_includes: bool,
    /// Views around the model, 1 to 16, laid out as one contact sheet (yaw step 360/grid, starting at `yaw`). Default 1.
    pub grid: Option<u32>,
    /// Views by name instead of `grid`, one cell each. Exact ones have no perspective, so units read off them are right at any depth: `+x`, `-x`, `+y`, `-y` (the side the camera is on), `top`, `bottom`. Also `3d` (at `yaw`/`pitch`), `quad` (+x, -y, top, 3d) and `all` (the six exact ones). At most 16.
    #[serde(default)]
    pub views: Vec<String>,
    /// Positions to mark on the picture and list in `report.markers`: `attachments`, `origin`, `bones`, `hitboxes`, `hull`, `eye`, `illum` or `all`.
    #[serde(default)]
    pub show: Vec<String>,
    /// Your own points to mark, each `[name=]x,y,z[:aim][@bone]` in model units, e.g. `muzzle=25.1,0.98,4.6`.
    #[serde(default)]
    pub marks: Vec<String>,
    /// Draw a numbered unit grid on the exact views. Without `views` it means `quad`.
    #[serde(default)]
    pub ruler: bool,
    /// Center every view on `x,y,z`, or on a mark, attachment, `origin` or bone by name.
    pub focus: Option<String>,
    /// Units across each view: small to zoom in. Default: the whole model, or a quarter of it with `focus`.
    pub span: Option<f32>,
    /// See inside: leave out everything more than this many units in front of the focus (0 cuts right through it).
    pub slice: Option<f32>,
    /// Light grey instead of the textures, to see the shape of dark parts.
    #[serde(default)]
    pub plain: bool,
    /// `transparent`, `#rrggbb` or `#rrggbbaa`. Default transparent, light blue when `views`, `show`, `marks` or `ruler` is used.
    pub background: Option<String>,
}
