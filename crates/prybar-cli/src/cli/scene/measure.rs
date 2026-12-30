use clap::Args;

#[derive(Debug, Args)]
pub struct MeasureArgs {
    /// One .mdl file or a package ref (`pak_dir.vpk:models/props/crate.mdl`).
    pub model: String,
    /// Positions to list, comma separated: attachments, origin, bones, hitboxes, hull, eye, illum or all. Attachments and origin when no option is given.
    #[arg(long, value_delimiter = ',')]
    pub show: Vec<String>,
    /// Check a point, `[name=]x,y,z[:aim][@bone]` in model units (`:+x` points its forward axis to +x; else it is turned like the attachment of that name, or like the model): nearest surface, place relative to its bone, offset from the attachment of that name, and the `$attachment` QC line. Repeat for several.
    #[arg(long, allow_hyphen_values = true)]
    pub point: Vec<String>,
    /// What is at a spot of an exact view, `<view>:<across>,<up>` in the units of its ruler, e.g. `+x:1.05,4.3`: always the axis value itself, also where the ruler runs backwards. Lists up to 24 surfaces, nearest first. Repeat for several.
    #[arg(long, allow_hyphen_values = true)]
    pub probe: Vec<String>,
    /// Find round openings (muzzles, pipes, sockets) facing +x, -x, +y, -y, top, bottom, or along an attachment.
    #[arg(long, allow_hyphen_values = true)]
    pub openings: Option<String>,
    /// List the openings closest to this first: `x,y,z`, or a point, attachment, `origin` or bone by name.
    #[arg(long, allow_hyphen_values = true)]
    pub focus: Option<String>,
    /// Body group choice as `<part>=<choice>`, each a name or an index. Repeat for several.
    #[arg(long)]
    pub bodygroup: Vec<String>,
    /// LOD index.
    #[arg(long, default_value_t = 0)]
    pub lod: usize,
    /// Sequence name or index to pose the model with; bind pose by default.
    #[arg(long)]
    pub sequence: Option<String>,
    /// Frame of the sequence (fractional, clamped to its range).
    #[arg(long, default_value_t = 0.0, allow_negative_numbers = true)]
    pub frame: f32,
    /// Do not look for `--sequence` in the model's `$includemodel` files.
    #[arg(long)]
    pub no_includes: bool,
}
