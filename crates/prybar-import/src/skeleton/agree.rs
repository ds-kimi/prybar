use glam::DMat4;

use crate::space::rigid;

/// How far a joint's node may sit from its bind pose, in Source units
/// and radians. Blender alone moves some by 0.0115 and 0.0024.
const MOVE: f64 = 0.02;
const TURN: f64 = 4e-3;

/// The mesh placement: what every joint gives, when all agree (a file may
/// have a transform baked into its matrices). Else the armature's or the
/// scene's, whichever more joints confirm; with as many, the one of the
/// size more joints have, as a pose seldom changes it; then the armature's.
///
/// Joints never outvote those two. In a posed file, joints that moved
/// together and joints at rest look the same, so any count needed to win
/// is wrong for some file; the caller warns about joints out of place.
pub fn choose(likely: [DMat4; 2], binding: &[Option<DMat4>], posed: &[DMat4]) -> DMat4 {
    let pairs = || {
        let all = binding.iter().zip(posed);
        all.filter_map(|(b, now)| Some((b.as_ref()?, now)))
    };
    let score = |c: &DMat4| {
        let fits = pairs().filter(|(b, now)| near(&(*c * **b), now));
        let sized = pairs().filter(|(b, now)| same_size(&(*c * **b), now));
        (fits.count(), sized.count())
    };
    let [armature, scene] = likely;
    let (first, second) = (score(&armature), score(&scene));
    // One joint always agrees with itself, posed or not.
    let count = pairs().count();
    if first.0.max(second.0) == 0 && count > 1 {
        let own = pairs().next().map(|(b, now)| *now * b.inverse());
        if let Some(own) = own.filter(|c| score(c).0 == count) {
            return own;
        }
    }
    if second > first {
        scene
    } else {
        armature
    }
}

fn same_size(a: &DMat4, b: &DMat4) -> bool {
    let size = |m: &DMat4| m.x_axis.truncate().length();
    (size(a) / size(b) - 1.0).abs() < 1e-2
}

pub fn near(a: &DMat4, b: &DMat4) -> bool {
    let (Some((qa, ta)), Some((qb, tb))) = (rigid(a), rigid(b)) else {
        return false;
    };
    same_size(a, b) && ta.distance(tb) < MOVE && qa.angle_between(qb) < TURN
}
