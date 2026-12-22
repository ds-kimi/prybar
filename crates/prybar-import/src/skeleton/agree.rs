use glam::DMat4;

use crate::space::rigid;

/// How far a joint's node may sit from its bind pose, in Source units
/// and radians. Blender alone moves some by 0.0115 and 0.0024.
const MOVE: f64 = 0.02;
const TURN: f64 = 4e-3;

/// The mesh placement most joints agree with: what the armature or the
/// scene says when it can be, as one bone's own matrix carries its
/// rounding into every vertex. A joint's own replaces it when most joints
/// share it: fewer may be a hand posed as one. Or when most joints say
/// the likely one is off in size, which a pose does not explain.
pub fn choose(likely: [DMat4; 2], binding: &[Option<DMat4>], posed: &[DMat4]) -> DMat4 {
    let pairs = || binding.iter().zip(posed);
    let agree = |c: &DMat4| {
        let fits = |(b, now): &(&Option<DMat4>, &DMat4)| b.is_some_and(|b| near(&(*c * b), now));
        pairs().filter(fits).count()
    };
    let [first, second] = likely;
    let (mut best, mut most) = (first, agree(&first));
    let count = agree(&second);
    if count > most.max(1) {
        (best, most) = (second, count);
    }
    // Every joint gets to propose: joints are listed in patterns (a posed
    // limb first, a control before each deform joint), so any sample can
    // miss the ones that agree. `joints::real` keeps a skin small enough.
    let own = pairs().filter_map(|(b, now)| Some(*now * b.as_ref()?.inverse()));
    let own: Vec<DMat4> = own.collect();
    let sized = |c: &DMat4| own.iter().filter(|o| same_size(o, c)).count() * 2 > own.len();
    for c in &own {
        if most == own.len() {
            break;
        }
        let count = agree(c);
        let rescaled = || !same_size(c, &first) && sized(c);
        if count > most && (count * 2 > own.len() || rescaled()) {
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
