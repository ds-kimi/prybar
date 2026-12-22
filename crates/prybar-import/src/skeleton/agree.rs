use glam::DMat4;

use crate::space::rigid;

/// How far a joint's node may sit from its bind pose, in Source units
/// and radians. Blender alone moves some by 0.0115 and 0.0024.
const MOVE: f64 = 0.02;
const TURN: f64 = 4e-3;

/// The mesh placement the joints agree with: what the armature or the
/// scene says when any joint confirms it, as one bone's own matrix
/// carries its rounding into every vertex and its pose into the model.
/// Only a majority overrules that. When no joint confirms them, half of
/// the joints do; and when both are off in size, which a pose does not
/// explain, the largest group does.
pub fn choose(likely: [DMat4; 2], binding: &[Option<DMat4>], posed: &[DMat4]) -> DMat4 {
    let pairs = || binding.iter().zip(posed);
    let agree = |c: &DMat4| {
        let fits = |(b, now): &(&Option<DMat4>, &DMat4)| b.is_some_and(|b| near(&(*c * b), now));
        pairs().filter(fits).count()
    };
    // Every joint gets to propose: joints are listed in patterns (a posed
    // limb first, a control before each deform joint), so any sample can
    // miss the ones that agree. `joints::real` keeps a skin small enough.
    let own = pairs().filter_map(|(b, now)| Some(*now * b.as_ref()?.inverse()));
    let own: Vec<DMat4> = own.collect();
    let sized = |c: &DMat4| own.iter().filter(|o| same_size(o, c)).count() * 2 > own.len();
    let [first, second] = likely.map(|c| ((agree(&c), sized(&c)), c));
    let ((mut most, fits), mut best) = if second.0 > first.0 { second } else { first };
    let need = match (most, fits) {
        (1.., _) => own.len() / 2 + 1,
        (0, true) => (own.len() / 2).max(2),
        (0, false) => 1,
    };
    for c in own.iter().filter(|c| sized(c)) {
        let count = agree(c);
        if count > most && count >= need {
            (best, most) = (*c, count);
        }
    }
    best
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
