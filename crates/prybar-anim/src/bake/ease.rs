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
    }
}
