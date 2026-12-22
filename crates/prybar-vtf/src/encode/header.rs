//! The fixed 80-byte header, the 7.3+ resource table and the thumbnail.

use super::format::{OutFormat, ONEBITALPHA};
use super::options::EncodeOptions;
use crate::color::to_linear;
use crate::Image;

const LOWRES_DXT1: i32 = 13;
const DXT1_ONEBITALPHA: i32 = 20;

pub struct Parts<'a> {
    pub width: u32,
    pub height: u32,
    pub mips: u8,
    /// The 1x1 mip: its colour is the image average in linear light,
    /// which is what the reflectivity field holds.
    pub average: &'a Image,
    pub thumb: (u32, u32, &'a [u8]),
}

/// Header plus thumbnail; the image data follows directly.
pub fn write(opts: &EncodeOptions, p: &Parts) -> Vec<u8> {
    let resources: u32 = if opts.minor >= 3 { 2 } else { 0 };
    let size = 80 + resources * 8;
    let mut b = fixed(opts, p, size);
    if resources > 0 {
        b[68..72].copy_from_slice(&resources.to_le_bytes());
        let thumb_end = size + p.thumb.2.len() as u32;
        for (tag, at) in [(0x01u8, size), (0x30, thumb_end)] {
            b.extend_from_slice(&[tag, 0, 0, 0]);
            b.extend_from_slice(&at.to_le_bytes());
        }
    }
    b.extend_from_slice(p.thumb.2);
    b
}

fn fixed(opts: &EncodeOptions, p: &Parts, size: u32) -> Vec<u8> {
    let mut b = Vec::with_capacity(size as usize + p.thumb.2.len());
    b.extend_from_slice(b"VTF\0");
    [7, opts.minor, size]
        .iter()
        .for_each(|v| b.extend_from_slice(&v.to_le_bytes()));
    b.extend_from_slice(&(p.width as u16).to_le_bytes());
    b.extend_from_slice(&(p.height as u16).to_le_bytes());
    b.extend_from_slice(&opts.flags.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes()); // frames
    b.extend_from_slice(&0u16.to_le_bytes()); // first frame
    b.resize(32, 0);
    let avg = p.average.rgba.get(..3).unwrap_or(&[0, 0, 0]);
    avg.iter()
        .for_each(|&c| b.extend_from_slice(&to_linear(c).to_le_bytes()));
    b.resize(48, 0);
    b.extend_from_slice(&1f32.to_le_bytes()); // bumpmap scale
                                              // Readers only promise transparent texels for the one-bit-alpha id.
    let id = match (opts.format, opts.flags & ONEBITALPHA != 0) {
        (OutFormat::Dxt1, true) => DXT1_ONEBITALPHA,
        (f, _) => f.id(),
    };
    b.extend_from_slice(&id.to_le_bytes());
    b.push(p.mips);
    b.extend_from_slice(&LOWRES_DXT1.to_le_bytes());
    b.extend_from_slice(&[p.thumb.0 as u8, p.thumb.1 as u8]);
    b.extend_from_slice(&1u16.to_le_bytes()); // depth
    b.resize(80, 0);
    b
}
