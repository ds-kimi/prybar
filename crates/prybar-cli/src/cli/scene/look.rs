use clap::Args;
use std::path::PathBuf;

/// How to look at a model, for every command that draws one.
#[derive(Debug, Args)]
pub struct LookArgs {
    /// Folder searched before the model's tree and the games, e.g. the
    /// output of `skin apply`, to preview files that are not packed yet.
    #[arg(long)]
    pub with: Option<PathBuf>,
    /// Image side in pixels, 16 to 4096. Default 1024, or 1536 for a strip.
    #[arg(long)]
    pub size: Option<u32>,
    /// Camera angle in degrees; 0 looks at the front of an HL2 character, positive moves toward the model's left.
    #[arg(long, default_value_t = 35.0, allow_negative_numbers = true)]
    pub yaw: f32,
    /// Degrees above the ground, within 89.
    #[arg(long, default_value_t = 15.0, allow_negative_numbers = true)]
    pub pitch: f32,
    /// Body group choice as `<part>=<choice>`, each a name or an index. Repeat for several.
    #[arg(long)]
    pub bodygroup: Vec<String>,
    /// Skin family index.
    #[arg(long, default_value_t = 0)]
    pub skin: usize,
    /// LOD index; falls back to LOD 0 where a part has fewer.
    #[arg(long, default_value_t = 0)]
    pub lod: usize,
    /// Do not look for `--sequence` in the model's `$includemodel` files
    /// (where a player model keeps its animations).
    #[arg(long)]
    pub no_includes: bool,
    /// Exact views without perspective, comma separated: +x, -x, +y, -y (the side the camera is on), top, bottom; also 3d, quad (+x,-y,top,3d) and all (the six exact ones). Also eye: a view model (v_...) as the player sees it, dark where a 16:9 screen ends; eye:62 for a ViewModelFOV other than 54. In a strip each is a row.
    #[arg(long, value_delimiter = ',', allow_hyphen_values = true)]
    pub view: Vec<String>,
    /// Positions to mark, comma separated: attachments, origin, bones, hitboxes, hull, eye, illum or all. A cross is in plain view, a hollow square is hidden behind or inside the model. Listed under `report.markers`.
    #[arg(long, value_delimiter = ',')]
    pub show: Vec<String>,
    /// Mark a point of your own, `[name=]x,y,z[:aim][@bone]` in model units. Over time one with a bone is there at the first moment and goes with it. Repeat for several.
    #[arg(long, allow_hyphen_values = true)]
    pub mark: Vec<String>,
    /// Numbered unit grid on the exact views (`--view quad` when none is given).
    #[arg(long)]
    pub ruler: bool,
    /// Center on `x,y,z`, or on a mark, attachment, `origin` or bone by name.
    #[arg(long, allow_hyphen_values = true)]
    pub focus: Option<String>,
    /// Units across the picture: small to zoom in. Default: the whole model, or a quarter of it with `--focus`.
    #[arg(long)]
    pub span: Option<f32>,
    /// See inside: leave out everything more than this many units in front of the focus (0 cuts right through it).
    #[arg(long, allow_negative_numbers = true)]
    pub slice: Option<f32>,
    /// Light grey instead of the textures, to see the shape of dark parts.
    #[arg(long)]
    pub plain: bool,
    /// `transparent`, `#rrggbb` or `#rrggbbaa`. Default transparent, light blue over time and with `--view`, `--show`, `--mark` or `--ruler`.
    #[arg(long)]
    pub background: Option<String>,
}
