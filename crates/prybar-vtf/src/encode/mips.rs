//! Mip chain. Each level halves the previous one. Colour is averaged in
//! linear light, so a fine light-dark pattern keeps its brightness when
//! it blurs; normal maps are averaged as vectors and renormalized, so
//! distant bumps do not flatten into short vectors that shade darker.

use crate::Image;
use std::sync::LazyLock;

static LINEAR: LazyLock<[f32; 256]> = LazyLock::new(|| {
    std::array::from_fn(|i| match i as f32 / 255.0 {
        c if c <= 0.04045 => c / 12.92,
        c => ((c + 0.055) / 1.055).powf(2.4),
    })
});

/// sRGB byte to linear light, 0.0 to 1.0.
pub fn to_linear(c: u8) -> f32 {
    LINEAR[c as usize]
}

/// Every level from `img` down to 1x1, full size first.
pub fn chain(img: &Image, normal: bool) -> Vec<Image> {
    let mut out = vec![img.clone()];
    loop {
        let last = &out[out.len() - 1];
        if last.width <= 1 && last.height <= 1 {
            return out;
        }
        let next = halve(last, normal);
        out.push(next);
    }
}

fn halve(img: &Image, normal: bool) -> Image {
    let (w, h) = ((img.width / 2).max(1), (img.height / 2).max(1));
    let (sx, sy) = ((img.width / w) as usize, (img.height / h) as usize);
    let src = img.width as usize;
    let mut rgba = Vec::with_capacity(w as usize * h as usize * 4);
    for y in 0..h as usize {
        for x in 0..w as usize {
            let mut acc = [0f32; 4];
            for (dy, dx) in (0..sy).flat_map(|dy| (0..sx).map(move |dx| (dy, dx))) {
                let at = ((y * sy + dy) * src + x * sx + dx) * 4;
                for (c, slot) in acc.iter_mut().enumerate() {
                    let v = img.rgba[at + c];
                    *slot += match c < 3 && !normal {
                        true => to_linear(v),
                        false => f32::from(v) / 255.0,
                    };
                }
            }
            rgba.extend(finish(acc.map(|v| v / (sx * sy) as f32), normal));
        }
    }
    Image {
        width: w,
        height: h,
        rgba,
    }
}

fn finish(mut v: [f32; 4], normal: bool) -> [u8; 4] {
    if normal {
        let xyz = [v[0], v[1], v[2]].map(|c| c * 2.0 - 1.0);
        let len = xyz.iter().map(|c| c * c).sum::<f32>().sqrt();
        if len > 1e-6 {
            (0..3).for_each(|i| v[i] = xyz[i] / len * 0.5 + 0.5);
        }
    } else {
        v.iter_mut().take(3).for_each(|c| {
            *c = match *c {
                l if l <= 0.003_130_8 => l * 12.92,
                l => 1.055 * l.powf(1.0 / 2.4) - 0.055,
            }
        });
    }
    v.map(|c| (c.clamp(0.0, 1.0) * 255.0 + 0.5) as u8)
}
