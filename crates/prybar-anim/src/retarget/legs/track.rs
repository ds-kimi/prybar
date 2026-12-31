use glam::{DQuat, DVec3};

use super::contact::pin;
use crate::math::Rigid;
use crate::retarget::size::hips;
use crate::retarget::work::Work;

/// Where the middle of the hips and both ankles go in the model.
pub struct Track {
    pub hips: Vec<DVec3>,
    pub feet: [Vec<DVec3>; 2],
    /// Over the ground, from the first frame to the last.
    pub travel: DVec3,
}

impl Track {
    pub fn new(w: &Work, poses: &[Vec<Rigid>], spin: DQuat, fps: f64) -> Self {
        let turn = w.to * spin;
        let here = |v: DVec3| turn * v * w.ratio;
        let foot = |side: usize| w.joints.legs[side].joints.map_or(0, |j| j[2]);
        let mut feet = [0, 1]
            .map(|side| -> Vec<DVec3> { poses.iter().map(|p| here(p[foot(side)].pos)).collect() });
        let mut way: Vec<DVec3> = poses.iter().map(|p| here(hips(p, &w.joints))).collect();
        // The feet stand on the ground most of the time; a single frame
        // below it is a mistake of the file.
        let mut lows: Vec<f64> = feet[0]
            .iter()
            .zip(&feet[1])
            .map(|(a, b)| a.z.min(b.z))
            .collect();
        lows.sort_by(f64::total_cmp);
        let (at, first) = (hips(&w.ours.pose, &w.body), way[0]);
        let up = w.ankle - lows[lows.len() / 50];
        let move_by = (at - first).with_z(up);
        for p in way.iter_mut().chain(feet.iter_mut().flatten()) {
            *p += move_by;
        }
        feet.iter_mut().for_each(|f| pin(f, (w.ankle, w.long), fps));
        let travel = (way[way.len() - 1] - way[0]).with_z(0.0);
        Track {
            hips: way,
            feet,
            travel,
        }
    }

    /// Takes the way over the ground off at one speed, so that swaying and
    /// the steps stay.
    pub fn stay(&mut self) {
        let last = self.hips.len().saturating_sub(1).max(1) as f64;
        for all in std::iter::once(&mut self.hips).chain(&mut self.feet) {
            for (i, p) in all.iter_mut().enumerate() {
                *p -= self.travel * (i as f64 / last);
            }
        }
    }
}
