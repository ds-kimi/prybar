use prybar_import::{Look, Picture};
use prybar_vtf::Image;

use crate::texture::decode_image;

/// Side of the texture made for a plain color: one DXT block.
const PLAIN: u32 = 4;

/// The pixels of `picture`, or why there are none.
pub fn decode(picture: &Picture) -> Result<Image, String> {
    let bytes = picture.data.clone()?;
    decode_image(bytes, &picture.name, None).map_err(|e| e.to_string())
}

pub fn white() -> Image {
    Image {
        width: PLAIN,
        height: PLAIN,
        rgba: vec![255; (PLAIN * PLAIN * 4) as usize],
    }
}

/// Source's pink and black, as our export draws what it cannot find.
pub fn checker() -> Image {
    let png = prybar_gltf::checker_png().to_vec();
    decode_image(png, "checker", None).unwrap_or_else(|_| white())
}

/// Whether `look` only shows the checker our export put on a material it
/// could not find.
pub fn lost(images: &[Picture], look: &Look) -> bool {
    let picture = look.base.and_then(|m| images.get(m.image));
    // Four pixels never take more; anything larger is not worth decoding.
    let small = |p: &&Picture| p.data.as_ref().is_ok_and(|d| d.len() < 4096);
    let image = picture.filter(small).and_then(|p| decode(p).ok());
    image.is_some_and(|i| i == checker())
}
