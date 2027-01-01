/// Decoded pixels, straight RGBA, rows top to bottom.
#[derive(Debug, Clone, PartialEq)]
pub struct Picture {
    pub(super) w: u32,
    pub(super) h: u32,
    pub(super) rgba: Vec<u8>,
}

impl Picture {
    /// `None` unless `rgba` holds exactly `w * h` pixels, at least one.
    pub fn new(w: u32, h: u32, rgba: Vec<u8>) -> Option<Picture> {
        let need = (w as usize).checked_mul(h as usize)?.checked_mul(4)?;
        (need > 0 && rgba.len() == need).then_some(Picture { w, h, rgba })
    }

    pub fn size(&self) -> (u32, u32) {
        (self.w, self.h)
    }

    pub fn rgba(&self) -> &[u8] {
        &self.rgba
    }

    /// Bilinear, channels 0 to 255. Each axis repeats, or goes on with
    /// its edge where `clamp` says so.
    pub fn sample(&self, uv: [f32; 2], clamp: [bool; 2]) -> [f32; 4] {
        let axis = |c: f32, n: u32, clamp: bool| {
            let x = c * n as f32 - 0.5;
            let x = if x.is_finite() { x } else { 0.0 };
            let at = |i: i64| match clamp {
                true => i.clamp(0, i64::from(n) - 1) as usize,
                false => i.rem_euclid(i64::from(n)) as usize,
            };
            let first = x.floor() as i64;
            (at(first), at(first.saturating_add(1)), x - x.floor())
        };
        let (x0, x1, fx) = axis(uv[0], self.w, clamp[0]);
        let (y0, y1, fy) = axis(uv[1], self.h, clamp[1]);
        std::array::from_fn(|c| {
            let at = |x, y| f32::from(self.rgba[(y * self.w as usize + x) * 4 + c]);
            let top = at(x0, y0) * (1.0 - fx) + at(x1, y0) * fx;
            let bottom = at(x0, y1) * (1.0 - fx) + at(x1, y1) * fx;
            top * (1.0 - fy) + bottom * fy
        })
    }
}
