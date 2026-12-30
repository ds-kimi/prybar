use glam::DVec2;

/// The `x` with `sum(p * p.dot(x)) = right` over points around their
/// own average: least squares in two unknowns. `None` when they are all
/// on one line.
pub fn solve(points: &[DVec2], right: DVec2) -> Option<DVec2> {
    let sum = |f: fn(&DVec2) -> f64| points.iter().map(f).sum::<f64>();
    let (xx, yy, xy) = (sum(|p| p.x * p.x), sum(|p| p.y * p.y), sum(|p| p.x * p.y));
    let det = xx * yy - xy * xy;
    if det.is_nan() || det <= 1e-9 * xx * yy {
        return None;
    }
    let x = DVec2::new(right.x * yy - right.y * xy, right.y * xx - right.x * xy);
    Some(x / det)
}
