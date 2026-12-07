//! Encoder settings from a template file and what the caller overrides.

use super::{EncodeSettings, FormatChoice};
use crate::Result;
use prybar_vtf::encode::{EIGHTBITALPHA, NORMAL, ONEBITALPHA};
use prybar_vtf::{EncodeOptions, Header, Image, OutFormat};

/// The template's settings (or a fresh 7.4 file in the format the pixels
/// call for), then every override the caller gave. A changed format
/// gets the alpha flags of the new one so the header never lies.
pub fn options(img: &Image, like: Option<&Header>, s: &EncodeSettings) -> Result<EncodeOptions> {
    let mut o = match like {
        Some(h) => EncodeOptions::like(h).map_err(|e| super::vtf_error("template", e))?,
        None => EncodeOptions::new(OutFormat::auto(img, false)),
    };
    if let Some(f) = s.format.map(|c| resolve(c, img)).filter(|f| *f != o.format) {
        o.flags = (o.flags & !(ONEBITALPHA | EIGHTBITALPHA)) | f.alpha_flags();
        o.format = f;
    }
    if let Some(v) = s.version {
        o.minor = v;
    }
    if let Some(m) = s.mips {
        o.mips = Some(m.max(1));
    }
    match s.normal {
        Some(true) => o.flags |= NORMAL,
        Some(false) => o.flags &= !NORMAL,
        None => {}
    }
    o.flags = s.flags.apply(o.flags)?;
    o.normal = o.flags & NORMAL != 0;
    Ok(o)
}

fn resolve(c: FormatChoice, img: &Image) -> OutFormat {
    match c {
        FormatChoice::Auto => OutFormat::auto(img, false),
        FormatChoice::Lossless => OutFormat::auto(img, true),
        FormatChoice::Dxt1 => OutFormat::Dxt1,
        FormatChoice::Dxt5 => OutFormat::Dxt5,
        FormatChoice::Bgr888 => OutFormat::Bgr888,
        FormatChoice::Bgra8888 => OutFormat::Bgra8888,
    }
}

/// The stored format's name, as `inspect` and VTFEdit show it, and
/// whether it keeps alpha other than fully opaque.
pub fn describe(o: &EncodeOptions) -> (&'static str, bool) {
    match o.format {
        OutFormat::Dxt1 if o.flags & ONEBITALPHA != 0 => ("DXT1 1-bit alpha", true),
        OutFormat::Dxt1 => ("DXT1", false),
        OutFormat::Dxt5 => ("DXT5", true),
        OutFormat::Bgr888 => ("BGR888", false),
        OutFormat::Bgra8888 => ("BGRA8888", true),
    }
}
