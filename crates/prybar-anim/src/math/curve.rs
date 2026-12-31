use glam::DVec3;

/// Straight pieces a curve between two points is measured in.
const PIECES: usize = 24;

/// The place `k` of the way along a smooth curve through `points`, at even
/// speed however far apart they are. Before 0 and after 1 it goes straight on.
pub fn along(points: &[DVec3], k: f64) -> DVec3 {
    let mut fine: Vec<DVec3> = points.first().copied().into_iter().collect();
    for i in 1..points.len() {
        let (a, b) = (points[i - 1], points[i]);
        // Past the ends the curve goes on as it came.
        let before = i.checked_sub(2).map_or(a * 2.0 - b, |j| points[j]);
        let after = points.get(i + 1).copied().unwrap_or(b * 2.0 - a);
        let piece = |n: usize| bent([before, a, b, after], n as f64 / PIECES as f64);
        fine.extend((1..=PIECES).map(piece));
    }
    let steps = || fine.windows(2).map(|w| (w[0], w[1], w[0].distance(w[1])));
    let real = || steps().filter(|s| s.2 > 0.0);
    let mut left = real().map(|s| s.2).sum::<f64>() * k;
    let last = real().count().saturating_sub(1);
    for (i, (a, b, long)) in real().enumerate() {
        if left <= long || i == last {
            return a.lerp(b, left / long);
        }
        left -= long;
    }
    fine.last().copied().unwrap_or(DVec3::ZERO)
}

/// A centripetal Catmull-Rom curve from the second point to the third: it
/// makes no loops where points are close together.
fn bent([a, b, c, d]: [DVec3; 4], k: f64) -> DVec3 {
    let gap = |a: DVec3, b: DVec3| a.distance(b).sqrt().max(1e-6);
    let (t1, t2) = (gap(a, b), gap(a, b) + gap(b, c));
    let t3 = t2 + gap(c, d);
    let t = t1 + (t2 - t1) * k;
    let mix = |a: DVec3, b: DVec3, from: f64, to: f64| a.lerp(b, (t - from) / (to - from));
    let (ab, bc, cd) = (mix(a, b, 0.0, t1), mix(b, c, t1, t2), mix(c, d, t2, t3));
    mix(mix(ab, bc, 0.0, t2), mix(bc, cd, t1, t3), t1, t2)
}
