use prybar_vtf::Vtf;

/// Largest side kept after picking a mip. Bigger textures are rare and
/// each would cost up to 64 MB decoded for detail only the largest
/// renders could show; bilinear sampling covers the rest.
const MAX_SIDE: u32 = 2048;
/// Squares of the missing checker across one UV unit.
const CHECKS: f32 = 8.0;

/// A decoded base texture, straight RGBA, rows top to bottom.
#[derive(Debug, Clone, PartialEq)]
pub struct Texture {
    w: u32,
    h: u32,
    rgba: Vec<u8>,
}

impl Texture {
    /// Decodes the first mip no wider or taller than `MAX_SIDE`.
    pub fn decode(bytes: Vec<u8>) -> Result<Texture, String> {
        let vtf = Vtf::parse(bytes).map_err(|e| e.to_string())?;
        let h = &vtf.header;
        let mut level = 0u8;
        while level + 1 < h.mips && (h.width >> level).max(h.height >> level) > MAX_SIDE {
            level += 1;
        }
        if (h.width >> level).max(h.height >> level) > MAX_SIDE * 2 {
            return Err("too large to draw and has no smaller mipmap".into());
        }
        let img = vtf.decode(level).map_err(|e| e.to_string())?;
        let need = (img.width as usize) * (img.height as usize) * 4;
        if img.width == 0 || img.height == 0 || img.rgba.len() != need {
            return Err("decoded to the wrong size".into());
        }
        let (w, h, rgba) = (img.width, img.height, img.rgba);
        Ok(Texture { w, h, rgba })
    }

    /// Size of the decoded pixels in memory.
    pub fn bytes(&self) -> usize {
        self.rgba.len()
    }

    /// Bilinear sample at `uv`, repeating as Source tiles every texture;
    /// channels 0 to 1. A non-finite coordinate reads the corner texel.
    pub fn sample(&self, uv: [f32; 2]) -> [f32; 4] {
        let axis = |c: f32, n: u32| {
            let x = c * n as f32 - 0.5;
            let x = if x.is_finite() { x } else { 0.0 };
            let f = x.floor();
            let i = (f as i64).rem_euclid(i64::from(n)) as usize;
            (i, (i + 1) % n as usize, x - f)
        };
        let (x0, x1, fx) = axis(uv[0], self.w);
        let (y0, y1, fy) = axis(uv[1], self.h);
        let at =
            |x: usize, y: usize, c: usize| f32::from(self.rgba[(y * self.w as usize + x) * 4 + c]);
        std::array::from_fn(|c| {
            let top = at(x0, y0, c) * (1.0 - fx) + at(x1, y0, c) * fx;
            let bottom = at(x0, y1, c) * (1.0 - fx) + at(x1, y1, c) * fx;
            (top * (1.0 - fy) + bottom * fy) / 255.0
        })
    }
}

/// Source's missing-texture look at `uv`: pink and black squares.
pub fn checker(uv: [f32; 2]) -> [u8; 4] {
    // Parity per axis: a sum of two saturated huge cells would overflow.
    let odd = |c: f32| ((c * CHECKS).floor() as i64).rem_euclid(2) == 1;
    if odd(uv[0]) == odd(uv[1]) {
        [255, 0, 255, 255]
    } else {
        [0, 0, 0, 255]
    }
}
