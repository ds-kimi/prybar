// limits: allow fns -- one short function per edit
//! Edits on decoded pixels, and the sRGB curve they and the mips share.

use crate::Image;
use std::sync::LazyLock;

static LINEAR: LazyLock<[f32; 256]> = LazyLock::new(|| {
    std::array::from_fn(|i| match i as f32 / 255.0 {
        c if c <= 0.04045 => c / 12.92,
        c => ((c + 0.055) / 1.055).powf(2.4),
    })
});

/// sRGB byte to linear light, 0.0 to 1.0.
pub(crate) fn to_linear(c: u8) -> f32 {
    LINEAR[c as usize]
}

/// Linear light to sRGB, both 0.0 to 1.0.
pub(crate) fn to_srgb(l: f32) -> f32 {
    match l {
        l if l <= 0.003_130_8 => l * 12.92,
        l => 1.055 * l.powf(1.0 / 2.4) - 0.055,
    }
}

impl Image {
    /// Turns a DirectX normal map (green down, Source's) into an OpenGL
    /// one (green up, glTF's), or back.
    pub fn flip_green(&mut self) {
        for px in self.rgba.as_chunks_mut::<4>().0 {
            px[1] = 255 - px[1];
        }
    }

    /// Makes a normal map `by` times as strong, 0 being flat.
    pub fn strengthen(&mut self, by: f32) {
        for px in self.rgba.as_chunks_mut::<4>().0 {
            let [x, y, z] = [px[0], px[1], px[2]].map(|c| f32::from(c) / 127.5 - 1.0);
            let v = [x * by, y * by, z];
            let len = v.iter().map(|c| c * c).sum::<f32>().sqrt().max(1e-6);
            let byte = |c: f32| ((c / len + 1.0) * 127.5 + 0.5) as u8;
            [px[0], px[1], px[2]] = v.map(byte);
        }
    }

    /// Multiplies every pixel by `factor`: colour in linear light, as
    /// glTF defines it, and alpha as stored.
    pub fn tint(&mut self, factor: [f32; 4]) {
        let table: [[u8; 256]; 4] = std::array::from_fn(|c| {
            std::array::from_fn(|i| {
                let v = match c {
                    3 => i as f32 / 255.0 * factor[3],
                    _ => to_srgb(to_linear(i as u8) * factor[c]),
                };
                (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8
            })
        });
        for px in self.rgba.as_chunks_mut::<4>().0 {
            *px = std::array::from_fn(|c| table[c][usize::from(px[c])]);
        }
    }
}
