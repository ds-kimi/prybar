//! Writes single-frame 2D VTF 7.2 to 7.5 files (DXT1, DXT5, BGR888,
//! BGRA8888) from RGBA pixels, after the VDC VTF page and the public
//! S3TC description. Multi-frame, cubemap and volume files only get
//! their flags changed, payload copied (see `set_flags`).

mod dxt;
mod flags;
mod format;
mod header;
mod mips;
mod options;

pub use flags::set_flags;
pub use format::{
    OutFormat, EIGHTBITALPHA, ENVMAP, NOLOD, NOMIP, NORMAL, ONEBITALPHA, POINT_SAMPLE,
};
pub use options::{full_chain, EncodeOptions};

use crate::error::{Error, Result};
use crate::header::MAX_SIDE;
use crate::Image;

/// Encodes `img` into a complete VTF file.
pub fn encode(img: &Image, opts: &EncodeOptions) -> Result<Vec<u8>> {
    check(img, opts)?;
    let chain = mips::chain(img, opts.normal);
    let count = opts
        .mips
        .map_or(chain.len(), |m| usize::from(m.max(1)).min(chain.len()));
    // The thumbnail is the first mip that fits 16x16, as the engine expects.
    let thumb = chain
        .iter()
        .find(|m| m.width.max(m.height) <= 16)
        .unwrap_or(&chain[chain.len() - 1]);
    let thumb_bytes = dxt::compress(thumb, dxt::Kind::Dxt1 { punch: false });
    let parts = header::Parts {
        width: img.width,
        height: img.height,
        mips: count as u8,
        average: &chain[chain.len() - 1],
        thumb: (thumb.width, thumb.height, &thumb_bytes),
    };
    let mut out = header::write(opts, &parts);
    for level in chain[..count].iter().rev() {
        out.extend(pixels(level, opts));
    }
    Ok(out)
}

fn check(img: &Image, opts: &EncodeOptions) -> Result<()> {
    let (w, h) = (img.width, img.height);
    if w == 0 || h == 0 || w > MAX_SIDE || h > MAX_SIDE {
        return Err(Error::Size(w, h));
    }
    let want = w as usize * h as usize * 4;
    if img.rgba.len() != want {
        return Err(Error::Pixels(img.rgba.len(), want));
    }
    if !w.is_power_of_two() || !h.is_power_of_two() {
        let ((wl, wu), (hl, hu)) = (options::pot_bounds(w), options::pot_bounds(h));
        let (lower, upper) = ((wl, hl), (wu, hu));
        #[rustfmt::skip]
        return Err(Error::NotPowerOfTwo { width: w, height: h, lower, upper });
    }
    match (2..=5).contains(&opts.minor) {
        true => Ok(()),
        false => Err(Error::BadVersion(opts.minor)),
    }
}

fn pixels(level: &Image, opts: &EncodeOptions) -> Vec<u8> {
    let px = level.rgba.as_chunks::<4>().0.iter();
    match opts.format {
        OutFormat::Dxt1 => dxt::compress(
            level,
            dxt::Kind::Dxt1 {
                punch: opts.flags & ONEBITALPHA != 0,
            },
        ),
        OutFormat::Dxt5 => dxt::compress(level, dxt::Kind::Dxt5),
        OutFormat::Bgr888 => px.flat_map(|p| [p[2], p[1], p[0]]).collect(),
        OutFormat::Bgra8888 => px.flat_map(|p| [p[2], p[1], p[0], p[3]]).collect(),
    }
}
