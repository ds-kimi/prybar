use serde::Serialize;

use super::round;
use super::split::{off, Tolerance};
use crate::math::Rigid;

/// Steps a beat has at least for its speed to have a shape.
const STEPS: usize = 4;
/// Share of the highest speed that is still fast.
const FAST: f64 = 0.8;

/// How fast a beat is, and how its speed goes.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Pace {
    /// On average, along the way it takes.
    pub units_per_second: f64,
    pub degrees_per_second: f64,
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub shape: Option<Shape>,
}

/// Only of a beat with a few frames.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Shape {
    /// When it is fastest, from 0 to 1 of the beat.
    pub fastest: f64,
    /// Share of the beat at 80 percent of that speed or more: 1 for one
    /// speed, 0.45 for `inout`. A move with a stronger ease is cut into
    /// several beats, each with its own.
    pub even: f64,
}

impl Pace {
    /// Units and degrees count as they do for the beats, by `t`. Each step
    /// has its own `seconds`: the last one of a thinned clip is shorter.
    pub(super) fn of(path: &[Rigid], t: Tolerance, seconds: &[f64]) -> Self {
        let steps = path.windows(2).zip(seconds);
        let steps: Vec<f64> = steps.map(|(w, s)| t.over(&w[0], &w[1]) / s).collect();
        let way = path.windows(2).map(|w| off(&w[0], &w[1]));
        let way = way.fold((0.0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1));
        let seconds: f64 = seconds.iter().sum();
        Pace {
            units_per_second: round(way.0 / seconds, 10.0),
            degrees_per_second: round(way.1 / seconds, 1.0),
            shape: Shape::of(&steps),
        }
    }
}

impl Shape {
    fn of(steps: &[f64]) -> Option<Self> {
        let top = steps.iter().copied().enumerate();
        let (at, top) = top.max_by(|a, b| a.1.total_cmp(&b.1))?;
        if steps.len() < STEPS || top <= 0.0 {
            return None;
        }
        let share = |n: f64| round(n / steps.len() as f64, 100.0);
        let fast = steps.iter().filter(|&&s| s >= FAST * top).count();
        Some(Shape {
            fastest: share(at as f64 + 0.5),
            even: share(fast as f64),
        })
    }
}

impl std::fmt::Display for Pace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (units, degrees) = (self.units_per_second, self.degrees_per_second);
        write!(f, "{units} units and {degrees} degrees a second")?;
        let Some(s) = self.shape else { return Ok(()) };
        let [fastest, even] = [s.fastest, s.even].map(|v| v * 100.0);
        write!(f, ", fastest at {fastest:.0}%, near that for {even:.0}%")
    }
}
