mod apply;
mod edit;
mod skin;
mod texture;
mod work;

use std::path::Path;

fn s(p: &Path) -> &str {
    p.to_str().unwrap()
}

/// A flat-colored square PNG.
fn png(path: &Path, rgb: [u8; 3], side: u32) {
    let px = image::Rgba([rgb[0], rgb[1], rgb[2], 255]);
    image::RgbaImage::from_fn(side, side, |_, _| px)
        .save(path)
        .unwrap();
}
