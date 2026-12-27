//! The Workshop shows previews as 512x512 squares and refuses files of
//! 1 MB or more, so still images are center-cropped, resized and saved
//! as JPEG. GIFs pass untouched: re-encoding would drop the animation.

mod info;

use std::path::{Path, PathBuf};

pub use info::{describe, PreviewInfo};

use image::{imageops::FilterType, DynamicImage, ImageReader, Limits};

use crate::WorkshopError;

pub const PREVIEW_SIDE: u32 = 512;
/// Steam's limit (exclusive).
pub const PREVIEW_MAX: u64 = 1024 * 1024;
/// Larger inputs are almost surely a mistake and would cost a lot to decode.
pub const SOURCE_MAX: u64 = 32 * 1024 * 1024;

/// Longest side decoded: a tiny file can claim a huge canvas.
const SIDE_MAX: u32 = 8192;

/// The path to upload: `path` itself when it already fits, else a
/// prepared copy written into `work`.
pub fn prepare_preview(path: &Path, work: &Path) -> Result<PathBuf, WorkshopError> {
    let size = std::fs::metadata(path)
        .map_err(|e| WorkshopError::io(path, e))?
        .len();
    if path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("gif"))
    {
        return Ok(path.to_path_buf());
    }
    let img = decode(path)?;
    let fits = img.width() == PREVIEW_SIDE && img.height() == PREVIEW_SIDE;
    if fits && size < PREVIEW_MAX {
        return Ok(path.to_path_buf());
    }
    let out = work.join("preview.jpg");
    square(&opaque(img))
        .to_rgb8()
        .save_with_format(&out, image::ImageFormat::Jpeg)
        .map_err(|e| WorkshopError::invalid("preview", e.to_string()))?;
    Ok(out)
}

/// Bounded decode, see [`SIDE_MAX`].
fn decode(path: &Path) -> Result<DynamicImage, WorkshopError> {
    let bad = |e: String| WorkshopError::invalid("preview", e);
    let mut reader = ImageReader::open(path)
        .map_err(|e| WorkshopError::io(path, e))?
        .with_guessed_format()
        .map_err(|e| WorkshopError::io(path, e))?;
    let mut limits = Limits::default();
    limits.max_image_width = Some(SIDE_MAX);
    limits.max_image_height = Some(SIDE_MAX);
    limits.max_alloc = Some(512 * 1024 * 1024);
    reader.limits(limits);
    reader.decode().map_err(|e| bad(e.to_string()))
}

/// Center crop to a square, then scale to the Workshop's side.
fn square(img: &DynamicImage) -> DynamicImage {
    let side = img.width().min(img.height()).max(1);
    let x = (img.width() - side) / 2;
    let y = (img.height() - side) / 2;
    img.crop_imm(x, y, side, side)
        .resize_exact(PREVIEW_SIDE, PREVIEW_SIDE, FilterType::CatmullRom)
}

/// JPEG has no alpha. Without this the colour an editor left under fully
/// clear pixels, often white, would show up; black is what is meant.
fn opaque(img: DynamicImage) -> DynamicImage {
    if !img.color().has_alpha() {
        return img;
    }
    let mut rgba = img.into_rgba8();
    for p in rgba.pixels_mut() {
        let a = u16::from(p[3]);
        p.0 = p.0.map(|c| (u16::from(c) * a / 255) as u8);
        p[3] = 255;
    }
    rgba.into()
}
