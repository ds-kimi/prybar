use glam::DVec3;

use crate::math::Rigid;
use crate::retarget::work::Work;

/// A foot that stands is turned as at rest, to about 20 degrees, and slower
/// than this in lengths of the leg a second.
const FLAT: f64 = 0.94;
const SLOW: f64 = 0.25;

/// In which frames each foot is turned as if it stood. Feet that never are
/// tell nothing, so all of their frames count.
pub fn flat(w: &Work, poses: &[Vec<Rigid>]) -> [Vec<bool>; 2] {
    let up = w.theirs.up;
    let one = |side: usize| -> Vec<bool> {
        let foot = w.joints.legs[side].joints.map(|j| j[2]);
        let level = |p: &Vec<Rigid>| {
            foot.is_some_and(|foot| {
                let turn = p[foot].rot * w.theirs.pose[foot].rot.conjugate();
                (turn * up).dot(up) > FLAT
            })
        };
        poses.iter().map(level).collect()
    };
    let both = [0, 1].map(one);
    match both.iter().flatten().any(|&f| f) {
        true => both,
        false => both.map(|side| vec![true; side.len()]),
    }
}

/// How high the ankle of a foot that stands is in the file. The feet of
/// somebody who kneels or lies are lower and tell nothing, unless there are
/// no others. A single frame below the ground is a mistake of the file.
pub fn ground(long: f64, flat: &[Vec<bool>; 2], feet: &[Vec<DVec3>; 2], fps: f64) -> f64 {
    let stands = |side: usize, f: usize| {
        let near = &feet[side][f.saturating_sub(1)..feet[side].len().min(f + 2)];
        let slow = |p: &[DVec3]| p[0].distance(p[1]) * fps < SLOW * long;
        flat[side][f] && near.windows(2).all(slow)
    };
    let all = (0..2).flat_map(|side| (0..feet[side].len()).map(move |f| (side, f)));
    let (stood, other): (Vec<_>, Vec<_>) = all.partition(|&(side, f)| stands(side, f));
    let some = if stood.is_empty() { other } else { stood };
    let mut high: Vec<f64> = some.into_iter().map(|(side, f)| feet[side][f].z).collect();
    high.sort_by(f64::total_cmp);
    high[high.len() / 50]
}
