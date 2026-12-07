//! Pictures to encode: PNG, TGA, JPEG, BMP (what image editors save),
//! or another VTF to re-encode.

use crate::{Result, ServiceError};
use image::imageops::FilterType;
use image::{ImageReader, Limits};
use prybar_vtf::{Image, MAX_SIDE};
use std::path::Path;

const FORMATS: &str = "PNG, TGA, JPEG, BMP or VTF";

/// Reads `path` as straight 8-bit RGBA. The format comes from the
/// content when it has a signature, else from the extension (TGA has
/// none). Sides above the VTF limit are refused before decoding.
pub fn load(path: &Path) -> Result<Image> {
    let bytes = std::fs::read(path).map_err(|e| ServiceError::io(path, e))?;
    let shown = path.display().to_string();
    if bytes.starts_with(b"VTF\0") {
        let vtf = prybar_vtf::Vtf::parse(bytes).map_err(|e| ServiceError::invalid(&shown, e))?;
        return vtf.decode(0).map_err(|e| ServiceError::invalid(&shown, e));
    }
    let mut reader = ImageReader::open(path)
        .and_then(ImageReader::with_guessed_format)
        .map_err(|e| ServiceError::io(path, e))?;
    if reader.format().is_none() {
        return Err(ServiceError::invalid(
            &shown,
            format!("not a {FORMATS} image"),
        ));
    }
    reader.limits(limits());
    let img = reader
        .decode()
        .map_err(|e| ServiceError::invalid(&shown, e))?
        .into_rgba8();
    let (width, height) = img.dimensions();
    Ok(Image {
        width,
        height,
        rgba: img.into_raw(),
    })
}

/// Sides above the VTF limit are refused before any pixel is decoded.
fn limits() -> Limits {
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_SIDE);
    limits.max_image_height = Some(MAX_SIDE);
    limits
}

/// The nearest power of two to `n` (ties go up, so detail is kept).
pub fn nearest_pot(n: u32) -> u32 {
    let up = n.max(1).checked_next_power_of_two().unwrap_or(MAX_SIDE);
    let down = (up / 2).max(1);
    let up = up.min(MAX_SIDE);
    if n - down.min(n) < up.saturating_sub(n) {
        down
    } else {
        up
    }
}

/// `img` resampled to the nearest power-of-two size on each side, or
/// unchanged when it already is one. Lanczos keeps edges sharp where a
/// box filter would blur a texture that is only slightly off.
pub fn resize_pot(img: Image) -> Image {
    let (w, h) = (nearest_pot(img.width), nearest_pot(img.height));
    if (w, h) == (img.width, img.height) {
        return img;
    }
    let Some(buf) = image::RgbaImage::from_raw(img.width, img.height, img.rgba.clone()) else {
        return img;
    };
    let out = image::imageops::resize(&buf, w, h, FilterType::Lanczos3);
    Image {
        width: w,
        height: h,
        rgba: out.into_raw(),
    }
}
