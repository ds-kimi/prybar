//! Pictures to encode: PNG, TGA, JPEG, BMP (what image editors save),
//! or another VTF to re-encode.

use crate::{Result, ServiceError};
use image::{ImageFormat, ImageReader, Limits};
use prybar_vtf::{Image, MAX_SIDE};
use std::io::Cursor;
use std::path::Path;

const FORMATS: &str = "PNG, TGA, JPEG, BMP or VTF";

/// Reads `path` as straight 8-bit RGBA. The format comes from the
/// content when it has a signature, else from the extension (TGA has
/// none).
pub fn load(path: &Path) -> Result<Image> {
    let bytes = std::fs::read(path).map_err(|e| ServiceError::io(path, e))?;
    let named = ImageFormat::from_path(path).ok();
    decode(bytes, &path.display().to_string(), named)
}

/// [`load`] for a file already in memory, `shown` in errors. `named` is
/// its format when the content does not tell. Sides above the VTF limit
/// are refused before decoding.
pub fn decode(bytes: Vec<u8>, shown: &str, named: Option<ImageFormat>) -> Result<Image> {
    let invalid = |e: &dyn std::fmt::Display| ServiceError::invalid(shown, e);
    if bytes.starts_with(b"VTF\0") {
        let vtf = prybar_vtf::Vtf::parse(bytes).map_err(|e| invalid(&e))?;
        return vtf.decode(0).map_err(|e| invalid(&e));
    }
    let mut reader = ImageReader::new(Cursor::new(bytes));
    if let Some(format) = named {
        reader.set_format(format);
    }
    let mut reader = reader.with_guessed_format().map_err(|e| invalid(&e))?;
    if reader.format().is_none() {
        return Err(invalid(&format!("not a {FORMATS} image")));
    }
    reader.limits(limits());
    let img = reader.decode().map_err(|e| invalid(&e))?.into_rgba8();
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
