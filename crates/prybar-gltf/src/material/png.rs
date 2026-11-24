//! Pixels to embedded PNG files.

/// Source's "missing texture" look as a 2x2 RGBA PNG: pink and black
/// squares. Stored encoded because the encoder's output depends on which
/// zlib backend the build picked, and exports should not.
const CHECKER: [u8; 79] = [
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 2, 0, 0, 0, 2, 8, 6, 0,
    0, 0, 114, 182, 13, 36, 0, 0, 0, 22, 73, 68, 65, 84, 120, 218, 99, 248, 207, 240, 255, 63, 3,
    3, 3, 8, 131, 88, 255, 255, 3, 0, 67, 206, 7, 249, 133, 81, 5, 90, 0, 0, 0, 0, 73, 69, 78, 68,
    174, 66, 96, 130,
];

/// Decodes the full-size mip of a VTF. Normal maps get their green
/// channel flipped: Source stores DirectX normals (green down), glTF
/// wants OpenGL ones (green up).
pub fn from_vtf(bytes: Vec<u8>, normal: bool) -> Result<Vec<u8>, String> {
    let vtf = prybar_vtf::Vtf::parse(bytes).map_err(|e| e.to_string())?;
    let mut img = vtf.decode(0).map_err(|e| e.to_string())?;
    if normal {
        for px in img.rgba.as_chunks_mut::<4>().0 {
            px[1] = 255 - px[1];
        }
    }
    encode(img.width, img.height, &img.rgba)
}

/// The 2x2 checker; drawn with nearest filtering so it stays sharp.
pub fn checker() -> &'static [u8] {
    &CHECKER
}

/// RGBA8 to PNG. Fails only when `rgba` does not hold `w * h` pixels.
fn encode(w: u32, h: u32, rgba: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut enc = png::Encoder::new(&mut out, w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut writer = enc.write_header().map_err(|e| e.to_string())?;
    writer.write_image_data(rgba).map_err(|e| e.to_string())?;
    writer.finish().map_err(|e| e.to_string())?;
    Ok(out)
}
