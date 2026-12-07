//! An edited picture as the 3D view and the grid want it: a mip chain
//! no wider than the GPU side, and a small thumbnail.

use std::path::Path;
use std::sync::Arc;

use gpui::RenderImage;
use prybar_service::skin::{self, SkinStatus};
use prybar_vtf::Image;

use crate::textures::pixels::{self, Channels};

/// Per material slot: GPU levels and thumbnail of its new picture.
pub type Landed = Vec<(usize, Arc<Vec<Image>>, Option<Arc<RenderImage>>)>;

/// A work file and the material slots drawing it, each with its cutout.
pub type Job = (String, Vec<(usize, bool)>);

/// Side of a slot thumbnail; the grid shows them at 64 points, so 128
/// stays sharp on a Retina screen.
const THUMB: u32 = 128;

/// Halves until the largest side fits `GPU_SIDE`, then down to 1x1,
/// as the stock textures are sent. Opaque materials get alpha 255 so
/// the cutout test only bites where the VMT asks.
pub fn gpu(img: Image, cutout: bool) -> Vec<Image> {
    let mut top = img;
    while top.width.max(top.height) > crate::textures::chain::GPU_SIDE {
        top = halve(&top);
    }
    if !cutout {
        top.rgba
            .iter_mut()
            .skip(3)
            .step_by(4)
            .for_each(|a| *a = 255);
    }
    let mut out = vec![top];
    while let Some(last) = out.last().filter(|l| l.width > 1 || l.height > 1) {
        let next = halve(last);
        out.push(next);
    }
    out
}

/// A 2x2 box filter; an odd or 1-wide side keeps its last texel.
pub fn halve(img: &Image) -> Image {
    let (w, h) = ((img.width / 2).max(1), (img.height / 2).max(1));
    let at = |x: u32, y: u32, c: usize| {
        let (x, y) = (x.min(img.width - 1), y.min(img.height - 1));
        let i = (y as usize * img.width as usize + x as usize) * 4 + c;
        u32::from(img.rgba.get(i).copied().unwrap_or(0))
    };
    let mut rgba = Vec::with_capacity(w as usize * h as usize * 4);
    for y in 0..h {
        for x in 0..w {
            let (sx, sy) = (x * 2, y * 2);
            for c in 0..4 {
                let sum =
                    at(sx, sy, c) + at(sx + 1, sy, c) + at(sx, sy + 1, c) + at(sx + 1, sy + 1, c);
                rgba.push(((sum + 2) / 4) as u8);
            }
        }
    }
    Image {
        width: w,
        height: h,
        rgba,
    }
}

/// The first level at most `THUMB` wide, colors only.
pub fn thumb(levels: &[Image]) -> Option<Arc<RenderImage>> {
    let pick = levels
        .iter()
        .find(|l| l.width.max(l.height) <= THUMB)
        .or(levels.last())?;
    pixels::image(pick.clone(), Channels::default())
}

/// Decodes the work files of `jobs` (with `scan`, only those changed
/// since extract), with the folder's status for the badges.
pub fn decode(dir: &Path, jobs: Vec<Job>, scan: bool) -> (Landed, Option<SkinStatus>) {
    let status = skin::status(dir).ok();
    let edited = |f: &str| (status.iter()).any(|s| s.changed.iter().any(|c| c.file == f));
    let mut out: Landed = Vec::new();
    for (file, users) in jobs.into_iter().filter(|(f, _)| !scan || edited(f)) {
        let Ok(img) = prybar_service::texture::load_image(&dir.join(&file)) else {
            continue;
        };
        for (i, cutout) in users {
            let l = gpu(img.clone(), cutout);
            out.push((i, Arc::new(l.clone()), thumb(&l)));
        }
    }
    (out, status)
}
