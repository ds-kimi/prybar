use crate::eye::Picture;

pub const WHITE: [u8; 4] = [255, 255, 255, 200];

pub fn plain(color: [u8; 4], side: u32) -> Picture {
    Picture::new(side, side, color.repeat((side * side) as usize)).unwrap()
}

/// A red disc, clear around it.
pub fn disc() -> Picture {
    let at = |i: i32| {
        let (x, y) = (i % 16 - 8, i / 16 - 8);
        let inside = x * x + y * y < 36;
        [255, 0, 0, if inside { 255 } else { 0 }]
    };
    Picture::new(16, 16, (0..256).flat_map(at).collect()).unwrap()
}

/// The pixel at `uv`.
pub fn at(p: &Picture, uv: [f32; 2]) -> [u8; 4] {
    p.sample(uv, [true; 2]).map(|c| c.round() as u8)
}
