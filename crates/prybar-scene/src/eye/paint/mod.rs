//! Paints the iris into the texture of an eye.

mod cover;
mod weights;

use super::{Corner, Picture};
use cover::Cover;

/// Side the texture of an eye is enlarged to at most. Valve's are 64
/// pixels for the whole ball, too few for the iris drawn on them.
const MAX_SIDE: u32 = 1024;
/// Texels of the result per texel of the iris texture, about: it spans
/// half of the ball, and its edge must stay sharp.
const DETAIL: u32 = 4;
const EDGE: [bool; 2] = [true; 2];

/// `base` with `iris` drawn over it where the shader would on `faces`.
/// `clamp` is how `base` is sampled. `EyeRefract` (`refract`) has the white
/// of the eye in the iris texture, which spans twice the size there, and
/// other data in its alpha: it is the whole eye.
pub fn paint(
    (base, clamp): (&Picture, [bool; 2]),
    (iris, refract): (&Picture, bool),
    faces: &[[Corner; 3]],
) -> Picture {
    let (w, h) = size(base, iris);
    let cover = Cover::of((w, h), clamp, faces);
    let mut rgba = Vec::with_capacity(w as usize * h as usize * 4);
    for (i, at) in cover.iris.iter().enumerate() {
        let (x, y) = (i as u32 % w, i as u32 / w);
        let uv = [(x as f32 + 0.5) / w as f32, (y as f32 + 0.5) / h as f32];
        let under = base.sample(uv, clamp);
        let color = match at {
            None => under,
            Some(at) if refract => {
                let [r, g, b, _] = iris.sample(at.map(|c| c * 0.5 + 0.25), EDGE);
                [r, g, b, 255.0]
            }
            Some(at) => over(under, iris.sample(*at, EDGE)),
        };
        rgba.extend(color.map(|c| c.round() as u8));
    }
    Picture { w, h, rgba }
}

/// The size of `base`, doubled until the iris keeps its detail.
fn size(base: &Picture, iris: &Picture) -> (u32, u32) {
    let (mut w, mut h) = base.size();
    let (across, down) = iris.size();
    let want = across.max(down).saturating_mul(DETAIL).min(MAX_SIDE);
    while w.max(h) < want {
        (w, h) = (w * 2, h * 2);
    }
    (w, h)
}

/// `top` over `under` by its alpha; the alpha of `under` stays.
fn over(under: [f32; 4], top: [f32; 4]) -> [f32; 4] {
    let k = top[3] / 255.0;
    let mix = |c: usize| under[c] + (top[c] - under[c]) * k;
    [mix(0), mix(1), mix(2), under[3]]
}
