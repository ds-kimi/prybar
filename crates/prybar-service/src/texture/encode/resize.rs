//! Sizes the engine takes: every side a power of two.

use image::imageops::FilterType;
use prybar_vtf::{Image, MAX_SIDE};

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
    resample(img, FilterType::Lanczos3)
}

/// [`resize_pot`] for a texture drawn with hard pixels, which blending
/// would smear.
pub fn resize_pot_hard(img: Image) -> Image {
    resample(img, FilterType::Nearest)
}

fn resample(img: Image, filter: FilterType) -> Image {
    let (w, h) = (nearest_pot(img.width), nearest_pot(img.height));
    if (w, h) == (img.width, img.height) {
        return img;
    }
    let Some(buf) = image::RgbaImage::from_raw(img.width, img.height, img.rgba.clone()) else {
        return img;
    };
    let out = image::imageops::resize(&buf, w, h, filter);
    Image {
        width: w,
        height: h,
        rgba: out.into_raw(),
    }
}
