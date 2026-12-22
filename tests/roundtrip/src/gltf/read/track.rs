use super::file::Glb;
use glam::DQuat;
use serde_json::Value;

/// Keys of one channel; `width` values per key.
#[derive(Debug, Clone)]
pub struct Track {
    pub times: Vec<f64>,
    pub values: Vec<f64>,
    pub width: usize,
    /// Hold each key instead of blending to the next.
    pub step: bool,
    /// What the node holds when nothing animates it.
    pub rest: Vec<f64>,
}

impl Track {
    pub fn read(glb: &Glb, sampler: &Value, rest: Vec<f64>) -> Option<Self> {
        // Cubic keys hold tangents too; neither writer makes them.
        let step = match sampler["interpolation"].as_str() {
            None | Some("LINEAR") => false,
            Some("STEP") => true,
            _ => return None,
        };
        let (times, _) = glb.numbers(&sampler["input"])?;
        let (values, width) = glb.numbers(&sampler["output"])?;
        Some(Self {
            times,
            values,
            width,
            step,
            rest,
        })
    }

    /// Every key close to the first.
    pub fn is_still(&self) -> bool {
        let far = |(i, v): (usize, &f64)| (v - self.values[i % self.width]).abs() > 1e-4;
        !self.values.iter().enumerate().any(far)
    }

    /// The value at time `t`, held outside the keys.
    pub fn sample(&self, t: f64) -> Option<Vec<f64>> {
        let after = self.times.partition_point(|&k| k < t);
        let b = after.min(self.times.len().checked_sub(1)?);
        let a = after.saturating_sub(1).min(b);
        let key = |i: usize| self.values.get(i * self.width..(i + 1) * self.width);
        let (from, to) = (key(a)?, key(b)?);
        let span = self.times[b] - self.times[a];
        let k = match ((t - self.times[a]) / span).clamp(0.0, 1.0) {
            // Outside the keys both ends are the same key.
            _ if span <= 0.0 => 0.0,
            k if self.step && k < 1.0 => 0.0,
            k => k,
        };
        if self.width == 4 {
            let (p, q) = (DQuat::from_slice(from), DQuat::from_slice(to));
            return Some(p.slerp(q, k).to_array().to_vec());
        }
        Some(from.iter().zip(to).map(|(x, y)| x + (y - x) * k).collect())
    }
}
