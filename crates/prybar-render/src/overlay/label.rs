use super::canvas::Canvas;
use super::line::line;
use super::spot::{Spot, State};
use super::text;

/// Left, top, right, bottom.
type Rect = [i32; 4];

/// Labels placed so far, so that none covers another.
#[derive(Default)]
pub struct Labels {
    taken: Vec<Rect>,
}

impl Labels {
    pub fn take(&mut self, r: Rect) {
        self.taken.push(r);
    }

    /// Keeps a marker's own cross clear.
    pub fn keep(&mut self, unit: i32, s: &Spot) {
        if s.state != State::Outside {
            let (x, y, r) = (s.x as i32, s.y as i32, 3 * unit);
            self.take([x - r, y - r, x + r, y + r]);
        }
    }

    /// Writes `name` in the closest free place around `at`, with a line
    /// back to it when that is not right next to it. With no free place
    /// it goes unnamed: the report still has it.
    pub fn put(&mut self, c: &mut Canvas, at: (f32, f32), (name, color): (&str, [u8; 4])) {
        let (w, h) = text::size(c, name);
        let (x, y) = (at.0 as i32, at.1 as i32);
        for ring in 1..=8 {
            let d = c.unit * (6 * ring - 1);
            let (l, r, t, b) = (x - d - w, x + d, y - d - h, y + d);
            let (mx, my) = (x - w / 2, y - h / 2);
            let around = [
                (r, t),
                (r, my),
                (r, b),
                (mx, t),
                (mx, b),
                (l, t),
                (l, my),
                (l, b),
            ];
            let free = around.into_iter().find(|&p| self.free(p, (w, h), c.side));
            if let Some((px, py)) = free {
                self.take([px, py, px + w, py + h]);
                if ring > 1 {
                    let near = [x.clamp(px, px + w) as f32, y.clamp(py, py + h) as f32];
                    line(c, [at.0, at.1], near, (1, color));
                }
                text::write(c, (px, py), name, color);
                return;
            }
        }
    }

    pub fn free(&self, (x, y): (i32, i32), (w, h): (i32, i32), side: i32) -> bool {
        let inside = x >= 0 && y >= 0 && x + w <= side && y + h <= side;
        let hits = |r: &Rect| x < r[2] && r[0] < x + w && y < r[3] && r[1] < y + h;
        inside && !self.taken.iter().any(hits)
    }
}
