use crate::Background;

/// A square color buffer (straight RGBA) with its depth buffer.
pub struct Target {
    pub side: u32,
    pub color: Vec<[u8; 4]>,
    pub(super) depth: Vec<f32>,
}

impl Target {
    pub fn new(side: u32, bg: Background) -> Self {
        let fill = match bg {
            Background::Transparent => [0; 4],
            Background::Solid(c) => c,
        };
        let n = side as usize * side as usize;
        Self {
            side,
            color: vec![fill; n],
            depth: vec![f32::INFINITY; n],
        }
    }

    /// Depth of the nearest solid surface at a pixel, infinite where
    /// there is none.
    pub fn depth_at(&self, x: u32, y: u32) -> f32 {
        let (x, y) = (x.min(self.side - 1), y.min(self.side - 1));
        let at = y as usize * self.side as usize + x as usize;
        self.depth.get(at).copied().unwrap_or(f32::INFINITY)
    }
}
