//! Formats the writer produces, and how any other format maps onto them.

use crate::Image;

/// Drawn without blending between pixels.
pub const POINT_SAMPLE: u32 = 0x1;
/// DXT1 punch-through: alpha below 128 becomes a transparent texel.
pub const ONEBITALPHA: u32 = 0x1000;
pub const EIGHTBITALPHA: u32 = 0x2000;
pub const NORMAL: u32 = 0x80;
pub const NOMIP: u32 = 0x100;
pub const NOLOD: u32 = 0x200;
/// Decides the file layout (6 or 7 faces), so it is never toggled.
pub const ENVMAP: u32 = 0x4000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutFormat {
    Dxt1,
    Dxt5,
    Bgr888,
    Bgra8888,
}

impl OutFormat {
    /// The `IMAGE_FORMAT_*` id written in the header.
    pub fn id(self) -> i32 {
        match self {
            OutFormat::Dxt1 => 13,
            OutFormat::Dxt5 => 15,
            OutFormat::Bgr888 => 3,
            OutFormat::Bgra8888 => 12,
        }
    }

    /// Closest writable format for an existing file's format id, so a
    /// replacement keeps its compression and its alpha (or lack of it).
    pub fn closest(id: i32) -> OutFormat {
        match id {
            13 | 20 => OutFormat::Dxt1,
            14 | 15 => OutFormat::Dxt5,
            2 | 3 | 4 | 5 | 9 | 10 | 16 | 17 | 22 => OutFormat::Bgr888,
            _ => OutFormat::Bgra8888,
        }
    }

    /// DXT1 when every pixel is opaque, DXT5 otherwise; `lossless`
    /// keeps every byte instead.
    pub fn auto(img: &Image, lossless: bool) -> OutFormat {
        let opaque = img.rgba.as_chunks::<4>().0.iter().all(|p| p[3] == 255);
        match (lossless, opaque) {
            (true, _) => OutFormat::Bgra8888,
            (false, true) => OutFormat::Dxt1,
            (false, false) => OutFormat::Dxt5,
        }
    }

    /// Alpha flags a fresh file of this format carries.
    pub fn alpha_flags(self) -> u32 {
        match self {
            OutFormat::Dxt5 | OutFormat::Bgra8888 => EIGHTBITALPHA,
            OutFormat::Dxt1 | OutFormat::Bgr888 => 0,
        }
    }
}
