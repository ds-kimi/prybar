use super::Step;
use crate::overlay::canvas::Canvas;
use crate::view::Axis;

/// The smallest round step (1, 2 or 5 times a power of ten) that leaves
/// room for its numbers.
pub(super) fn step(span: f64, c: &Canvas) -> Step {
    let room = f64::from(c.unit * 40) / f64::from(c.side.max(1));
    let least = (span * room).max(1e-6);
    let ten = 10f64.powf(least.log10().floor());
    let of = |m: f64| (m * ten >= least * 0.999).then_some(m);
    let m = [1.0, 2.0, 5.0].into_iter().find_map(of).unwrap_or(10.0);
    let size = m * ten;
    Step {
        size,
        parts: if m == 2.0 { 4 } else { 5 },
        decimals: (-(size.log10() + 1e-6).floor()).max(0.0) as usize,
    }
}

/// Every fine line in view: its number (a multiple of the step's parts
/// is a major one) and its pixel, counted from `from`.
pub(super) fn ticks(a: &Axis, s: &Step, side: i32) -> Vec<(i64, i32)> {
    let (from, to) = (f64::from(a.from), f64::from(a.to));
    let fine = s.size / s.parts as f64;
    let first = (from.min(to) / fine).ceil() as i64;
    let last = (from.max(to) / fine).floor() as i64;
    let at = |n: i64| (n as f64 * fine - from) / (to - from) * f64::from(side);
    // A span too fine for the numbers it sits at has no lines to draw.
    let count = last.saturating_sub(first).clamp(-1, 1000);
    let all = (0..=count).map(|i| (first + i, at(first + i)));
    all.filter(|(_, p)| p.is_finite())
        .map(|(n, p)| (n, p.floor() as i32))
        .collect()
}
