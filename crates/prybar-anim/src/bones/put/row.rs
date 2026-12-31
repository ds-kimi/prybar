use glam::DVec3;

use super::bounds;
use crate::bones::NewBone;

/// Joints of a row, and how far along it something is.
pub struct Row {
    pub joints: Vec<DVec3>,
    axis: DVec3,
    from: f64,
    step: f64,
}

impl Row {
    /// `count` bones along `places`, each in the middle of what is there.
    pub fn new(b: &NewBone, count: usize, places: &[DVec3]) -> Option<Self> {
        let (min, max) = bounds(places.iter().copied());
        let side = max - min;
        let longest = match side.max_element() {
            m if m == side.z => DVec3::NEG_Z,
            m if m == side.x => DVec3::X,
            _ => DVec3::Y,
        };
        let axis = b.axis.map_or(longest, |a| a.0).normalize();
        let along = places.iter().map(|p| p.dot(axis));
        let (from, till) = along.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| {
            (a.min(v), b.max(v))
        });
        let step = (till - from) / count as f64;
        let mut row = Row {
            joints: Vec::new(),
            axis,
            from,
            step,
        };
        // Nothing to go along: all of it is in one plane across the axis.
        (step > 1e-6).then(|| {
            row.joints = row.middles(count, places);
            row
        })
    }

    /// The mesh may bend, and may have no vertices at some joint: that one
    /// is in line with the last that had.
    fn middles(&self, count: usize, places: &[DVec3]) -> Vec<DVec3> {
        let mut near: Vec<Vec<DVec3>> = vec![Vec::new(); count];
        for &p in places {
            let i = self.along(p).round().max(0.0) as usize;
            near[i.min(count - 1)].push(p - self.axis * p.dot(self.axis));
        }
        let middle = |all: &Vec<DVec3>| {
            let (a, b) = bounds(all.iter().copied());
            (!all.is_empty()).then(|| (a + b) / 2.0)
        };
        let near: Vec<Option<DVec3>> = near.iter().map(middle).collect();
        let mut last = near.iter().flatten().next().copied().unwrap_or_default();
        let joint = |(i, m): (usize, &Option<DVec3>)| {
            last = m.unwrap_or(last);
            last + self.axis * (self.from + self.step * i as f64)
        };
        near.iter().enumerate().map(joint).collect()
    }

    /// In bones from the start.
    fn along(&self, p: DVec3) -> f64 {
        (p.dot(self.axis) - self.from) / self.step
    }

    /// The bones that move `p`: one in its middle, both halfway at a joint.
    pub fn weights(&self, p: DVec3) -> [(usize, f64); 2] {
        let last = self.joints.len() - 1;
        let c = (self.along(p) - 0.5).clamp(0.0, last as f64);
        let i = c.floor() as usize;
        [(i, 1.0 - c.fract()), ((i + 1).min(last), c.fract())]
    }
}
