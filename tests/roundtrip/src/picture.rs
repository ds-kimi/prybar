//! How different two renders are, so "looks the same" is a number.

/// A channel may move this much (of 255) before the pixel counts as
/// changed: resampled textures and rounding stay below it.
const CHANNEL_TOLERANCE: u8 = 24;

/// Share of changed pixels up to which two renders count as the same:
/// edges move by a pixel when vertices are welded again.
pub const LIMIT: f64 = 0.01;

/// Share of the pixels either picture draws that differ. Empty
/// background is left out: it would hide a change on a thin model. For a
/// texture `whole` counts every pixel, as its alpha may mean anything.
pub fn diff(a: &[u8], b: &[u8], whole: bool) -> Result<f64, String> {
    let (a, b) = (decode(a)?, decode(b)?);
    if a.len() != b.len() {
        return Err("renders differ in size".into());
    }
    let (mut drawn, mut changed) = (0usize, 0usize);
    for (x, y) in a.iter().zip(&b) {
        if !whole && x[3] == 0 && y[3] == 0 {
            continue;
        }
        drawn += 1;
        let far = x
            .iter()
            .zip(y)
            .any(|(p, q)| p.abs_diff(*q) > CHANNEL_TOLERANCE);
        changed += usize::from(far);
    }
    if drawn == 0 {
        return Err("both renders are empty".into());
    }
    Ok(changed as f64 / drawn as f64)
}

/// 8-bit RGBA pixels of a PNG written by prybar or Blender.
fn decode(png: &[u8]) -> Result<Vec<[u8; 4]>, String> {
    let mut dec = png::Decoder::new(std::io::Cursor::new(png));
    dec.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = dec.read_info().map_err(|e| e.to_string())?;
    let size = reader.output_buffer_size().ok_or("render too large")?;
    let mut buf = vec![0; size];
    let info = reader.next_frame(&mut buf).map_err(|e| e.to_string())?;
    if info.color_type != png::ColorType::Rgba {
        return Err(format!(
            "expected an RGBA render, got {:?}",
            info.color_type
        ));
    }
    Ok(buf[..info.buffer_size()].as_chunks::<4>().0.to_vec())
}

#[cfg(test)]
mod tests {
    use super::diff;

    fn png(pixels: &[[u8; 4]]) -> Vec<u8> {
        let mut out = Vec::new();
        let mut enc = png::Encoder::new(&mut out, pixels.len() as u32, 1);
        enc.set_color(png::ColorType::Rgba);
        let mut w = enc.write_header().unwrap();
        w.write_image_data(pixels.as_flattened()).unwrap();
        w.finish().unwrap();
        out
    }

    #[test]
    fn counts_changed_pixels_over_drawn_ones() {
        let a = png(&[[0; 4], [200, 0, 0, 255], [9, 9, 9, 255]]);
        let b = png(&[[0; 4], [190, 0, 0, 255], [99, 9, 9, 255]]);
        assert_eq!(diff(&a, &a, false), Ok(0.0));
        assert_eq!(diff(&a, &b, false), Ok(0.5));
        assert_eq!(diff(&a, &b, true), Ok(1.0 / 3.0));
        assert!(diff(&a, &png(&[[0; 4]]), false).is_err());
    }
}
