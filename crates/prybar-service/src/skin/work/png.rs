//! PNG bytes and the hashes `status` compares.

use crate::{Result, ServiceError};
use prybar_vtf::Image;

/// `img` as PNG bytes.
pub fn encode(img: &Image) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    let enc = image::codecs::png::PngEncoder::new(&mut out);
    image::ImageEncoder::write_image(
        enc,
        &img.rgba,
        img.width,
        img.height,
        image::ExtendedColorType::Rgba8,
    )
    .map_err(|e| ServiceError::invalid("png", e))?;
    Ok(out)
}

/// FNV-1a 64 in hex: stable across builds, which `skin.json` needs
/// (the std hasher is not).
pub fn hash(bytes: &[u8]) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{h:016x}")
}

/// The hash of the alpha channel alone, so a colour edit is told apart
/// from an alpha edit.
pub fn alpha_hash(img: &Image) -> String {
    let alpha: Vec<u8> = img.rgba.iter().skip(3).step_by(4).copied().collect();
    hash(&alpha)
}
