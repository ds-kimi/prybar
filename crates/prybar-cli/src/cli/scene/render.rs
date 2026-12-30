use clap::Args;
use std::path::PathBuf;

#[derive(Debug, Args)]
pub struct RenderArgs {
    /// One .mdl file or a package ref (`pak_dir.vpk:models/props/crate.mdl`).
    pub model: String,
    /// Folder searched before the model's tree and the games, e.g. the
    /// output of `skin apply`, to preview files that are not packed yet.
    #[arg(long)]
    pub with: Option<PathBuf>,
    /// PNG file to write; parent folders are created.
    #[arg(long, short)]
    pub out: PathBuf,
    /// Image side in pixels, 16 to 4096.
    #[arg(long, default_value_t = 1024)]
    pub size: u32,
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
    /// Sequence name or index to pose the model with; bind pose by default.
    #[arg(long)]
    pub sequence: Option<String>,
    /// Frame of the sequence (fractional, clamped to its range).
    #[arg(long, default_value_t = 0.0, allow_negative_numbers = true)]
    pub frame: f32,
    /// Do not look for `--sequence` in the model's `$includemodel` files
    /// (where a player model keeps its animations).
    #[arg(long)]
    pub no_includes: bool,
    /// Views around the model (1 to 16) as one contact sheet.
    #[arg(long, default_value_t = 1)]
    pub grid: u32,
    /// Exact views without perspective, comma separated: +x, -x, +y, -y (the side the camera is on), top, bottom; also 3d, quad (+x,-y,top,3d) and all (the six exact ones).
    #[arg(long, value_delimiter = ',', allow_hyphen_values = true)]
    pub view: Vec<String>,
    /// Positions to mark, comma separated: attachments, origin, bones, hitboxes, hull, eye, illum or all. A cross is in plain view, a hollow square is hidden behind or inside the model. Listed under `report.markers`.
    #[arg(long, value_delimiter = ',')]
    pub show: Vec<String>,
    /// Mark a point of your own, `[name=]x,y,z[:aim][@bone]` in model units. Repeat for several.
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
    /// `transparent`, `#rrggbb` or `#rrggbbaa`. Default transparent, light blue with `--view`, `--show`, `--mark` or `--ruler`.
    #[arg(long)]
    pub background: Option<String>,
}
