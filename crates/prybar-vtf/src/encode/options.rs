//! What to write: format, version, flags, mips, and the "like" template.

use super::format::{OutFormat, NORMAL};
use crate::error::{Error, Result};
use crate::header::Header;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncodeOptions {
    pub format: OutFormat,
    /// Minor version, 2 to 5.
    pub minor: u32,
    pub flags: u32,
    /// Mip levels to write; `None` writes the full chain down to 1x1.
    pub mips: Option<u8>,
    /// Filters mips as unit vectors instead of sRGB colour.
    pub normal: bool,
}

impl EncodeOptions {
    /// A fresh 7.4 texture with a full mip chain.
    pub fn new(format: OutFormat) -> EncodeOptions {
        EncodeOptions {
            format,
            minor: 4,
            flags: format.alpha_flags(),
            mips: None,
            normal: false,
        }
    }

    /// Settings that make a replacement behave like `h` in game: same
    /// version, format, flags and mip count. A full chain stays a full
    /// chain so a higher-resolution reskin still mips down to 1x1.
    pub fn like(h: &Header) -> Result<EncodeOptions> {
        let kind = match (h.frames, h.faces, h.depth) {
            (f, _, _) if f > 1 => Some("animated"),
            (_, f, _) if f > 1 => Some("cubemap"),
            (_, _, d) if d > 1 => Some("volume"),
            _ => None,
        };
        if let Some(kind) = kind {
            return Err(Error::NotReencodable(kind));
        }
        let mips = (h.mips != full_chain(h.width, h.height)).then_some(h.mips.max(1));
        Ok(EncodeOptions {
            format: OutFormat::closest(h.format_id),
            // 7.0 and 7.1 headers lack the depth field; 7.2 reads the same.
            minor: h.minor.max(2),
            flags: h.flags,
            mips,
            normal: h.flags & NORMAL != 0,
        })
    }
}

/// Mip levels from `w` x `h` down to 1x1.
pub fn full_chain(w: u32, h: u32) -> u8 {
    (32 - w.max(h).max(1).leading_zeros()) as u8
}

/// Powers of two on either side of `n`, for the size error message.
pub fn pot_bounds(n: u32) -> (u32, u32) {
    let up = n.max(1).checked_next_power_of_two().unwrap_or(1 << 31);
    match up == n {
        true => (n, n),
        false => ((up / 2).max(1), up),
    }
}
