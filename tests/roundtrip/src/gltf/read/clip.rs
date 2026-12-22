use super::file::{at, Glb};
use super::nodes::name;
use glam::DQuat;
use serde_json::Value;
use std::collections::BTreeMap;

/// Keys of one channel; `width` values per key.
#[derive(Debug, Clone)]
pub struct Track {
    pub times: Vec<f64>,
    pub values: Vec<f64>,
    pub width: usize,
    /// Hold each key instead of blending to the next.
    pub step: bool,
}

#[derive(Debug, Clone)]
pub struct Clip {
    pub name: String,
    /// Keys of the densest channel, and its length.
    pub keys: usize,
    pub seconds: f64,
    /// By `(node name, path)`.
    pub tracks: BTreeMap<(String, String), Track>,
}

impl Clip {
    pub fn read(glb: &Glb, anim: &Value) -> Option<Self> {
        let mut tracks = BTreeMap::new();
        for ch in anim["channels"].as_array()? {
            let sampler = anim["samplers"].get(at(&ch["sampler"])?)?;
            // Cubic keys hold tangents too; neither writer makes them.
            let step = match sampler["interpolation"].as_str() {
                None | Some("LINEAR") => false,
                Some("STEP") => true,
                _ => return None,
            };
            let (times, _) = glb.numbers(&sampler["input"])?;
            let (values, width) = glb.numbers(&sampler["output"])?;
            let node = glb.list("nodes").get(at(&ch["target"]["node"])?)?;
            let path = ch["target"]["path"].as_str()?.to_owned();
            let track = Track {
                times,
                values,
                width,
                step,
            };
            tracks.insert((name(node), path), track);
        }
        let last = |t: &Track| t.times.last().copied().unwrap_or(0.0);
        Some(Self {
            name: name(anim),
            keys: tracks.values().map(|t| t.times.len()).max().unwrap_or(0),
            seconds: tracks.values().map(last).fold(0.0, f64::max),
            tracks,
        })
    }
}

impl Track {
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
