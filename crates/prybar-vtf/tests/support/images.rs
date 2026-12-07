//! Synthetic test images: a smooth gradient that shows banding, and a
//! busy "photo-like" pattern that stresses the block compressor.
#![allow(dead_code)]

use prybar_vtf::Image;

/// Diagonal colour ramps with an alpha ramp across.
pub fn gradient(w: u32, h: u32) -> Image {
    let rgba = (0..w * h)
        .flat_map(|i| {
            let (x, y) = (i % w, i / w);
            let fx = x as f32 / w.max(2).saturating_sub(1) as f32;
            let fy = y as f32 / h.max(2).saturating_sub(1) as f32;
            [fx, fy, (fx + fy) / 2.0, 1.0 - fx].map(|v| (v * 255.0).round() as u8)
        })
        .collect();
    Image {
        width: w,
        height: h,
        rgba,
    }
}

/// Soft shapes, edges and a little noise, like a real diffuse texture.
pub fn photo(w: u32, h: u32) -> Image {
    let rgba = (0..w * h)
        .flat_map(|i| {
            let (x, y) = ((i % w) as f32, (i / w) as f32);
            let noise = (i.wrapping_mul(2_654_435_761) >> 27) as f32;
            let wave = ((x * 0.05).sin() + (y * 0.07).cos()) * 50.0;
            let edge = if (x + y * 0.5) as u32 % 64 < 32 {
                40.0
            } else {
                0.0
            };
            let r = 120.0 + wave + edge + noise;
            let g = 90.0 + wave * 0.6 + noise;
            let b = 60.0 + edge * 1.5 - wave * 0.3;
            let a = 128.0 + wave * 2.0;
            [r, g, b, a].map(|v| v.clamp(0.0, 255.0) as u8)
        })
        .collect();
    Image {
        width: w,
        height: h,
        rgba,
    }
}

/// Peak signal-to-noise ratio over the channels set in `mask` (R, G, B, A).
pub fn psnr(a: &[u8], b: &[u8], mask: [bool; 4]) -> f64 {
    let (mut sum, mut n) = (0f64, 0f64);
    let pairs = a.iter().zip(b).enumerate().filter(|(i, _)| mask[i % 4]);
    for (_, (x, y)) in pairs {
        sum += (f64::from(*x) - f64::from(*y)).powi(2);
        n += 1.0;
    }
    match sum {
        0.0 => f64::INFINITY,
        s => 10.0 * (255.0f64.powi(2) / (s / n)).log10(),
    }
}
