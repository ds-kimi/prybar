use crate::spec::Ease;

/// How far along a move is when `k` of its time is over. Plain
/// arithmetic only, so it is the same everywhere.
pub fn eased(ease: Ease, k: f64) -> f64 {
    let back = 1.0 - k;
    match ease {
        _ if k >= 1.0 => 1.0,
        Ease::Hold => 0.0,
        Ease::Linear => k,
        Ease::In => k * k,
        Ease::Out => 1.0 - back * back,
        Ease::InOut => k * k * (3.0 - 2.0 * k),
        // Passes the end by about 6 percent.
        Ease::Snap => 1.0 - 2.3 * back * back * back + 1.3 * back * back,
        Ease::Curve(c) => curve(c, k),
    }
}

/// The height of the curve with handles `x1, y1` and `x2, y2` where it is
/// `k` wide. It never goes back in time, so halving finds the place; always
/// as many times, so every system gets the same.
fn curve([x1, y1, x2, y2]: [f64; 4], k: f64) -> f64 {
    let at = |s: f64, a: f64, b: f64| {
        let r = 1.0 - s;
        3.0 * r * r * s * a + 3.0 * r * s * s * b + s * s * s
    };
    let (mut low, mut high) = (0.0, 1.0);
    for _ in 0..40 {
        let s = (low + high) / 2.0;
        if at(s, x1, x2) < k {
            low = s;
        } else {
            high = s;
        }
    }
    at((low + high) / 2.0, y1, y2)
}
