//! Images to VTF: the one encoder path behind `texture` encode, the
//! skin `apply` and the GUI texture editor.

mod flags;
mod input;
mod resize;
mod settings;
mod vtf_flags;

pub use flags::{names as flag_names, FlagEdit};
pub(crate) use input::decode as decode_image;
pub use input::load as load_image;
pub use resize::{nearest_pot, resize_pot};
pub use vtf_flags::{edit_vtf_flags, write as write_file, FlagsReport};

use crate::{Result, ServiceError};
use prybar_vtf::encode::POINT_SAMPLE;
use prybar_vtf::{EncodeOptions, Header, Image};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// The stored format asked for; `auto` picks DXT1 for opaque pixels and
/// DXT5 otherwise, `lossless` BGRA8888.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FormatChoice {
    Auto,
    Lossless,
    Dxt1,
    Dxt5,
    Bgr888,
    Bgra8888,
}

/// Overrides on top of the template (or of a fresh 7.4 file); `None`
/// keeps the template's value.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EncodeSettings {
    pub format: Option<FormatChoice>,
    /// Minor version, 2 to 5.
    pub version: Option<u32>,
    /// Mip levels to write; 1 writes none. `None`: the template's count,
    /// or the full chain.
    pub mips: Option<u8>,
    /// Treat as a normal map: sets the flag and filters mips as vectors.
    pub normal: Option<bool>,
    pub flags: FlagEdit,
    /// Resample a size that is not a power of two to the nearest one.
    pub resize_pot: bool,
}

/// An encoded file and the settings that made it.
#[derive(Debug, Clone)]
pub struct Encoded {
    pub bytes: Vec<u8>,
    pub options: EncodeOptions,
    pub width: u32,
    pub height: u32,
    /// The source size when `resize_pot` changed it.
    pub resized_from: Option<[u32; 2]>,
    /// Things the caller should know: alpha the format drops.
    pub notes: Vec<String>,
}

/// Encodes `img` like `like` (an existing texture's header) with the
/// overrides in `s`. A size that is not a power of two is bad input
/// (exit 4) naming the nearest sizes, unless `s.resize_pot`.
pub fn encode_image(img: Image, like: Option<&Header>, s: &EncodeSettings) -> Result<Encoded> {
    let from = [img.width, img.height];
    let hard = s.flags.apply(like.map_or(0, |h| h.flags))? & POINT_SAMPLE != 0;
    let img = match s.resize_pot {
        true if hard => resize::resize_pot_hard(img),
        true => resize_pot(img),
        false => img,
    };
    let resized_from = (from != [img.width, img.height]).then_some(from);
    let options = settings::options(&img, like, s)?;
    let (_, keeps_alpha) = settings::describe(&options);
    let opaque = img.rgba.as_chunks::<4>().0.iter().all(|p| p[3] == 255);
    let mut notes = Vec::new();
    if !keeps_alpha && !opaque {
        let (name, _) = settings::describe(&options);
        notes.push(format!(
            "{name} stores no alpha: the image's transparency is dropped"
        ));
    }
    let bytes = prybar_vtf::encode(&img, &options).map_err(|e| vtf_error("image", e))?;
    #[rustfmt::skip]
    return Ok(Encoded { bytes, options, width: img.width, height: img.height, resized_from, notes });
}

/// What `encode_file` wrote.
#[derive(Debug, Clone, Serialize)]
pub struct EncodeReport {
    pub input: PathBuf,
    pub out: PathBuf,
    /// The texture whose settings were copied.
    pub like: Option<PathBuf>,
    pub width: u32,
    pub height: u32,
    pub resized_from: Option<[u32; 2]>,
    pub format: &'static str,
    pub version: String,
    pub flags: u32,
    pub flag_names: Vec<String>,
    pub mips: u8,
    pub bytes: u64,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
}

/// Encodes the image file `input` into `out`, copying the settings of
/// the VTF file `like` when given. An existing `out` is only replaced
/// with `overwrite`, so a typo never destroys someone's texture.
pub fn encode_file(
    input: &Path,
    out: &Path,
    like: Option<&Path>,
    s: &EncodeSettings,
    overwrite: bool,
) -> Result<EncodeReport> {
    if out.exists() && !overwrite {
        let msg = format!("{} exists; pass overwrite to replace it", out.display());
        return Err(ServiceError::Usage(msg));
    }
    let header = like.map(vtf_flags::read_header).transpose()?;
    let e = encode_image(input::load(input)?, header.as_ref(), s)?;
    vtf_flags::write(out, &e.bytes)?;
    Ok(report(input, out, like, e))
}

fn report(input: &Path, out: &Path, like: Option<&Path>, e: Encoded) -> EncodeReport {
    let (format, _) = settings::describe(&e.options);
    let mips = Header::parse(&e.bytes).map_or(1, |h| h.mips);
    EncodeReport {
        input: input.to_owned(),
        out: out.to_owned(),
        like: like.map(Path::to_owned),
        width: e.width,
        height: e.height,
        resized_from: e.resized_from,
        format,
        version: format!("7.{}", e.options.minor),
        flags: e.options.flags,
        flag_names: flag_names(e.options.flags),
        mips,
        bytes: e.bytes.len() as u64,
        notes: e.notes,
    }
}

/// VTF writer errors: a bad version is a usage mistake, everything else
/// is about the input (size, pixels, a file kind that cannot be redone).
pub(crate) fn vtf_error(input: &str, e: prybar_vtf::Error) -> ServiceError {
    match e {
        prybar_vtf::Error::BadVersion(_) => {
            ServiceError::Usage(format!("{e}; the writer makes 7.2 to 7.5"))
        }
        prybar_vtf::Error::NotPowerOfTwo { .. } => {
            ServiceError::invalid(input, format!("{e}; resize it or use resize pot"))
        }
        _ => ServiceError::invalid(input, e),
    }
}
