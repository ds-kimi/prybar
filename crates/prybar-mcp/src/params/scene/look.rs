use schemars::JsonSchema;
use serde::Deserialize;

// Not a doc comment: it would become the description of what flattens it.
// How to look at a model, for every tool that draws one.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct LookArgs {
    /// Absolute folder searched before the model's own tree and the games, e.g. the `out` of apply_skins: previews or lists files that are not packed yet (origin `override`).
    pub with: Option<String>,
    /// Image side in pixels, 16 to 4096. Default 1024, or 1536 for a strip. At most 2048 when the picture is returned.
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
    /// Look for a sequence the model lacks in its `$includemodel` files, where a player model keeps its animations (e.g. `idle_all_01`, `run_all_01`). Default true.
    #[serde(default = "crate::params::yes")]
    pub with_includes: bool,
    /// Views by name instead of `grid`, one cell each. Exact ones have no perspective, so units read off them are right at any depth: `+x`, `-x`, `+y`, `-y` (the side the camera is on), `top`, `bottom`. Also `3d` (at `yaw`/`pitch`), `quad` (+x, -y, top, 3d) and `all` (the six exact ones). Also `eye`: a view model (`v_...`) as the player sees it, dark where a 16:9 screen ends; `eye:62` for a `ViewModelFOV` other than 54. At most 16. In a strip each is a row.
    #[serde(default)]
    pub views: Vec<String>,
    /// Positions to mark on the picture and list in `report.markers`: `attachments`, `origin`, `bones`, `hitboxes`, `hull`, `eye`, `illum` or `all`.
    #[serde(default)]
    pub show: Vec<String>,
    /// Your own points to mark, each `[name=]x,y,z[:aim][@bone]` in model units, e.g. `muzzle=25.1,0.98,4.6`. Over time one with a bone is there at the first moment and goes with it.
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
    /// `transparent`, `#rrggbb` or `#rrggbbaa`. Default transparent, light blue over time and when `views`, `show`, `marks` or `ruler` is used.
    pub background: Option<String>,
}
