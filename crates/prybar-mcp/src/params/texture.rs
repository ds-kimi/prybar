use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Debug, Deserialize, JsonSchema)]
pub struct EncodeTextureArgs {
    /// Absolute path of the source: an image (`.png`, `.tga`, `.jpg`, `.bmp`; width and height must be powers of two unless `resize` is `pot`), or a `.vtf` to only change its flags (pixels kept byte for byte).
    pub input: String,
    /// Absolute path of the `.vtf` to write; parent folders are created.
    pub out: String,
    /// Absolute path of an existing `.vtf` whose version, format, flags and mip count are copied, so a replacement behaves like the original in game. Strongly recommended when replacing a game texture.
    pub like: Option<String>,
    /// `auto` (DXT1 if every pixel is opaque, else DXT5), `lossless` (BGRA8888), `dxt1`, `dxt5`, `bgr888` or `bgra8888`. Default: the `like` file's, or `auto`.
    pub format: Option<String>,
    /// VTF minor version 2 to 5 (7.4 default, or the `like` file's).
    pub version: Option<u32>,
    /// Mip levels to write; 1 writes none. Default: the `like` file's count, or the full chain.
    pub mips: Option<u8>,
    /// Treat as a normal map: sets the flag and filters mips as vectors.
    #[serde(default)]
    pub normal: bool,
    /// Flags to turn on, by name (`no_lod`, `clamp_s`, `point_sample`, `anisotropic`...) or number (`0x200`).
    #[serde(default)]
    pub flags_set: Vec<String>,
    /// Flags to turn off, same spelling. Clearing wins over `flags_set`.
    #[serde(default)]
    pub flags_clear: Vec<String>,
    /// `pot` resamples a size that is not a power of two to the nearest one; otherwise such an image is an error that lists the nearest sizes.
    pub resize: Option<String>,
    /// Replace an existing `out`. Needs `confirm: true`: ask the user first.
    #[serde(default)]
    pub overwrite: bool,
    /// Must be true when `overwrite` is true.
    #[serde(default)]
    pub confirm: bool,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct TextureInfoArgs {
    /// Absolute path of a `.vtf` file.
    pub file: String,
}
