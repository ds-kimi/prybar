use glam::DVec3;

use crate::math::Rigid;
use crate::retarget::work::Work;

/// A foot that stands is turned as at rest, to about 20 degrees, and slower
/// than this in lengths of the leg a second.
const FLAT: f64 = 0.94;
const SLOW: f64 = 0.25;

/// How high the ankle of a foot that stands is in the file. The feet of
/// somebody who kneels or lies are lower and tell nothing, unless there are
/// no others. A single frame below the ground is a mistake of the file.
pub fn ground(w: &Work, poses: &[Vec<Rigid>], feet: &[Vec<DVec3>; 2], fps: f64) -> f64 {
    let up = w.theirs.up;
    let flat = |side: usize, f: usize| {
        let Some([_, _, foot]) = w.joints.legs[side].joints else {
            return false;
        };
        let turn = poses[f][foot].rot * w.theirs.pose[foot].rot.conjugate();
        let near = &feet[side][f.saturating_sub(1)..feet[side].len().min(f + 2)];
        let slow = near
            .windows(2)
            .all(|p| p[0].distance(p[1]) * fps < SLOW * w.long);
        (turn * up).dot(up) > FLAT && slow
    };
    let all = (0..2).flat_map(|side| (0..poses.len()).map(move |f| (side, f)));
    let (stands, other): (Vec<_>, Vec<_>) = all.partition(|&(side, f)| flat(side, f));
    let some = if stands.is_empty() { other } else { stands };
    let mut high: Vec<f64> = some.into_iter().map(|(side, f)| feet[side][f].z).collect();
    high.sort_by(f64::total_cmp);
    high[high.len() / 50]
}
