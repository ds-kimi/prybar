use super::canvas::Canvas;

/// A straight opaque line `width` pixels thick, cut to the picture first
/// so one that runs far outside costs nothing.
pub fn line(c: &mut Canvas, a: [f32; 2], b: [f32; 2], (width, color): (i32, [u8; 4])) {
    let Some((a, b)) = clip(a, b, c.side as f32) else {
        return;
    };
    let d = [b[0] - a[0], b[1] - a[1]];
    let steps = d[0].abs().max(d[1].abs()).ceil().max(1.0);
    for i in 0..=steps as i32 {
        let t = i as f32 / steps;
        let (x, y) = (a[0] + d[0] * t, a[1] + d[1] * t);
        let at = |v: f32| v.floor() as i32 - (width - 1) / 2;
        c.rect((at(x), at(y)), (width, width), color);
    }
}

/// The part of `a`-`b` inside a square of `side` (Liang-Barsky).
fn clip(a: [f32; 2], b: [f32; 2], side: f32) -> Option<([f32; 2], [f32; 2])> {
    let (mut t0, mut t1) = (0.0f32, 1.0f32);
    for i in 0..2 {
        let d = b[i] - a[i];
        for (p, q) in [(-d, a[i]), (d, side - a[i])] {
            if p == 0.0 && q < 0.0 {
                return None;
            }
            if p < 0.0 {
                t0 = t0.max(q / p);
            } else if p > 0.0 {
                t1 = t1.min(q / p);
            }
        }
    }
    let at = |t: f32| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
    let ends = (at(t0), at(t1));
    let finite = ends.0.iter().chain(&ends.1).all(|v| v.is_finite());
    (t0 <= t1 && finite).then_some(ends)
}
