use serde::Serialize;

use super::round;
use super::split::Tolerance;
use crate::math::Rigid;

/// Steps a beat has at least for its speed to have a shape.
const STEPS: usize = 4;
/// Share of the highest speed that is still fast.
const FAST: f64 = 0.8;

/// How the speed goes in a beat.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Pace {
    /// When it is fastest, from 0 to 1 of the beat.
    pub fastest: f64,
    /// Share of the beat at 80 percent of that speed or more: 1 for one
    /// speed, 0.45 for `inout`. A move with a stronger ease is cut into
    /// several beats, each with its own.
    pub even: f64,
}

impl Pace {
    /// Units and degrees count as they do for the beats, by `t`.
    pub(super) fn of(path: &[Rigid], t: Tolerance) -> Option<Self> {
        let steps: Vec<f64> = path.windows(2).map(|w| t.over(&w[0], &w[1])).collect();
        let top = steps.iter().copied().enumerate();
        let (at, top) = top.max_by(|a, b| a.1.total_cmp(&b.1))?;
        if steps.len() < STEPS || top <= 0.0 {
            return None;
        }
        let share = |n: f64| round(n / steps.len() as f64, 100.0);
        let fast = steps.iter().filter(|&&s| s >= FAST * top).count();
        Some(Pace {
            fastest: share(at as f64 + 0.5),
            even: share(fast as f64),
        })
    }
}
