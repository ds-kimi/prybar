//! The 2D preview of a slot on the skins grid: the work PNG once edited
//! (or what the game will get, encoded like the original), and the UV
//! wireframe over it.

use std::path::PathBuf;
use std::sync::Arc;

use prybar_service::skin::uv_template;
use prybar_service::texture::{encode_image, load_image, texture, EncodeSettings};
use prybar_vtf::{Header, Image};

use crate::textures::pixels::{self, Channels};
use crate::textures::view::{TextureView, Work};
use crate::textures::TextureSet;

/// Where the picture comes from.
enum Source {
    /// The stock texture, by `$basetexture` name.
    Stock(String),
    /// The edited work PNG, with the original header to encode like.
    Edited(PathBuf, Option<Header>),
}

/// The decode for the selected slot when the skins view changes it (an
/// edited slot, or the UV overlay); `None` leaves the plain stock decode.
pub fn work(v: &TextureView, mip: u8, ch: Channels) -> Option<Work> {
    let set = v.set.clone()?;
    let (m, s) = (v.selected, &v.skins);
    let edited = s
        .live
        .contains_key(&m)
        .then(|| s.file_of(&set, m))
        .flatten();
    let source = match (edited, s.work.as_ref()) {
        (Some(t), Some(w)) => {
            let header = prybar_service::skin::header_of(t).filter(|_| s.compressed);
            Source::Edited(w.dir.join(&t.file), header)
        }
        _ if s.uv => Source::Stock(set.slots.get(m)?.report.base_texture.clone()?),
        _ => return None,
    };
    let uv = s.uv;
    Some(Box::new(move || {
        let mut img = picture(&set, source, mip)?;
        if uv {
            let lines = uv_template(&set.ir, &set.skins.families, m, img.width, img.height);
            overlay(&mut img, &lines);
        }
        pixels::shown(img, ch)
    }))
}

fn picture(set: &Arc<TextureSet>, source: Source, mip: u8) -> Result<Image, String> {
    match source {
        Source::Stock(base) => Ok(texture(&set.sources, &base, mip)
            .map_err(|e| e.to_string())?
            .image),
        Source::Edited(path, header) => {
            let img = load_image(&path).map_err(|e| e.to_string())?;
            let Some(h) = header else {
                return Ok((0..mip).fold(img, |i, _| super::levels::halve(&i)));
            };
            let e = encode_image(img, Some(&h), &EncodeSettings::default())
                .map_err(|e| e.to_string())?;
            let vtf = prybar_vtf::Vtf::parse(e.bytes).map_err(|e| e.to_string())?;
            let last = vtf.header.mips.max(1) - 1;
            vtf.decode(mip.min(last)).map_err(|e| e.to_string())
        }
    }
}

/// Template lines in a cyan that reads on most textures, drawn opaque
/// so they stay visible whichever channels are on.
fn overlay(img: &mut Image, lines: &Image) {
    const INK: [u8; 4] = [40, 220, 255, 255];
    let pairs = (img.rgba.as_chunks_mut::<4>().0.iter_mut()).zip(lines.rgba.as_chunks::<4>().0);
    for (px, _) in pairs.filter(|(_, l)| l[3] > 0) {
        *px = INK;
    }
}
