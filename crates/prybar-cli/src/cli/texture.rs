use clap::{Args, ValueEnum};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum FormatChoiceArg {
    /// DXT1 when every pixel is opaque, DXT5 otherwise.
    Auto,
    /// BGRA8888, no compression.
    Lossless,
    Dxt1,
    Dxt5,
    Bgr888,
    Bgra8888,
}

#[derive(Debug, Args)]
pub struct TextureArgs {
    /// A `.vtf` file, an image (`.png`, `.tga`, `.jpg`, `.bmp`), or with
    /// `--material` a model (`.mdl` or `pak.vpk:models/x.mdl`) whose
    /// tree and games are searched. The output extension picks the
    /// direction: `.png` decodes a VTF, `.vtf` encodes an image (or, from
    /// a VTF, only changes its flags and keeps the pixels byte for byte).
    pub input: String,
    /// File to write (`.png` or `.vtf`). Not needed with `--info`.
    #[arg(long, short, required_unless_present = "info")]
    pub out: Option<PathBuf>,
    /// Print the VTF's size, format, version, flags and mip count; write nothing.
    #[arg(long, conflicts_with_all = ["material", "out"])]
    pub info: bool,
    /// Material name as the model lists it, e.g. `models/props/crate01`.
    #[arg(long, short)]
    pub material: Option<String>,
    /// Decode: mip level, 0 = full size (clamped to the smallest).
    #[arg(long, default_value_t = 0)]
    pub level: u8,
    /// Encode: stored format. `auto` is DXT1 for opaque pixels and DXT5
    /// otherwise; `lossless` is BGRA8888. Default: the `--like` file's.
    #[arg(long, value_enum)]
    pub format: Option<FormatChoiceArg>,
    /// Encode: VTF minor version, 2 to 5 (default 4, or the `--like` file's).
    #[arg(long)]
    pub version: Option<u32>,
    /// Encode: number of mip levels to write (default: full chain).
    #[arg(long, conflicts_with = "no_mips")]
    pub mips: Option<u8>,
    /// Encode: write no mipmaps.
    #[arg(long)]
    pub no_mips: bool,
    /// Encode: treat as a normal map (sets the flag, filters mips as vectors).
    #[arg(long)]
    pub normal: bool,
    /// Encode: copy version, format, flags and mip count of this VTF, so
    /// a reskin behaves like the original in game.
    #[arg(long)]
    pub like: Option<PathBuf>,
    /// Encode or re-flag: turn a flag on by name (`no_lod`, `clamp_s`,
    /// `0x200`...). Repeat for several.
    #[arg(long)]
    pub flag: Vec<String>,
    /// Encode or re-flag: turn a flag off. Clearing wins over `--flag`.
    #[arg(long)]
    pub clear_flag: Vec<String>,
    /// Encode: resample a size that is not a power of two to the nearest
    /// one (`pot`); without it such an image is rejected with exit 4.
    #[arg(long, value_name = "pot")]
    pub resize: Option<String>,
    /// Replace an existing output file.
    #[arg(long)]
    pub overwrite: bool,
}
