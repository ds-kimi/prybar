use glam::Vec2;

use super::super::Corner;
use super::weights::weights;

/// Texels painted past the edge of a triangle, so that filtering and the
/// first mipmaps do not mix in what is outside.
const PAD: f32 = 4.0;
/// Texels looked at for one eye. A real one takes about a million; only a
/// crafted model stacks triangles for more.
const MAX_LOOKS: usize = 1 << 26;

/// Which texels of the texture show which point of the iris.
pub struct Cover {
    size: (u32, u32),
    clamp: [bool; 2],
    pub iris: Vec<Option<[f32; 2]>>,
    /// How far outside of its triangle each texel is.
    off: Vec<f32>,
    looks: usize,
}

impl Cover {
    pub fn of(size: (u32, u32), clamp: [bool; 2], faces: &[[Corner; 3]]) -> Cover {
        let texels = size.0 as usize * size.1 as usize;
        let mut cover = Cover {
            size,
            clamp,
            iris: vec![None; texels],
            off: vec![f32::INFINITY; texels],
            looks: 0,
        };
        for face in faces {
            cover.triangle(face);
        }
        cover
    }

    fn triangle(&mut self, face: &[Corner; 3]) {
        let size = Vec2::new(self.size.0 as f32, self.size.1 as f32);
        let p = face.map(|c| Vec2::from_array(c.uv) * size);
        let low = (p[0].min(p[1]).min(p[2]) - PAD).floor();
        let high = (p[0].max(p[1]).max(p[2]) + PAD).ceil();
        let span = high - low;
        let area = (p[1] - p[0]).perp_dot(p[2] - p[0]);
        // Also false for NaN. A sound eye fits its texture once.
        let sound = area.abs() > 1e-6 && span.cmple(size * 2.0 + 4.0 * PAD).all();
        if !sound || !low.is_finite() {
            return;
        }
        self.looks = self.looks.saturating_add(span.x as usize * span.y as usize);
        if self.looks > MAX_LOOKS {
            return;
        }
        for y in 0..span.y as i64 {
            for x in 0..span.x as i64 {
                let at = low + Vec2::new(x as f32, y as f32);
                let part = weights(&p, area, at + 0.5);
                if let Some(i) = self.texel(at) {
                    self.put(i, part, face);
                }
            }
        }
    }

    /// The texel at `at`, repeated or cut like the texture.
    fn texel(&self, at: Vec2) -> Option<usize> {
        let axis = |c: f32, n: u32, clamp: bool| {
            let (c, n) = (c as i64, i64::from(n));
            let inside = !clamp || (0..n).contains(&c);
            inside.then(|| c.rem_euclid(n) as usize)
        };
        let x = axis(at.x, self.size.0, self.clamp[0])?;
        let y = axis(at.y, self.size.1, self.clamp[1])?;
        Some(y * self.size.0 as usize + x)
    }

    /// The nearest triangle has the texel, the first of those over it.
    fn put(&mut self, i: usize, (part, off): ([f32; 3], f32), face: &[Corner; 3]) {
        if off <= PAD && off < self.off[i] {
            self.off[i] = off;
            let axis = |c: usize| (0..3).map(|k| part[k] * face[k].iris[c]).sum();
            self.iris[i] = Some([axis(0), axis(1)]);
        }
    }
}
