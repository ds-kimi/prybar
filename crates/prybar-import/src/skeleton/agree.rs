use glam::DMat4;

use crate::space::rigid;

/// How far a joint's node may sit from its bind pose, in Source units
/// and radians. Blender alone moves some by 0.0115 and 0.0024.
const MOVE: f64 = 0.02;
const TURN: f64 = 4e-3;

/// The mesh placement most joints agree with: what the armature or the
/// scene says when it explains as many as any joint does by itself, as
/// one bone's own matrix carries its rounding into every vertex. Another
/// needs two joints behind it (alone, a posed bone always agrees with
/// itself) or the likely one to be off in size, which no pose explains.
pub fn choose(likely: [DMat4; 2], binding: &[Option<DMat4>], posed: &[DMat4]) -> DMat4 {
    let pairs = || binding.iter().zip(posed);
    let agree = |c: &DMat4| {
        let fits = |(b, now): &(&Option<DMat4>, &DMat4)| b.is_some_and(|b| near(&(*c * b), now));
        pairs().filter(fits).count()
    };
    let own = pairs().filter_map(|(b, now)| Some(*now * b.as_ref()?.inverse()));
    let own: Vec<DMat4> = own.collect();
    // When most joints agree, a sample across the list holds one of them;
    // trying all would let a file of many skins stall the import. Not the
    // first ones: those may be one posed limb.
    let step = own.len().div_ceil(16).max(1);
    let own = own.into_iter().step_by(step);
    let (mut best, mut most) = (likely[0], agree(&likely[0]));
    for c in likely.into_iter().skip(1).chain(own) {
        let count = agree(&c);
        let sized = (size(&c) / size(&likely[0]) - 1.0).abs() < 1e-2;
        if count > most && (count > 1 || !sized) {
            (best, most) = (c, count);
        }
    }
    best
}

fn size(m: &DMat4) -> f64 {
    m.x_axis.truncate().length()
}

pub fn near(a: &DMat4, b: &DMat4) -> bool {
    let (Some((qa, ta)), Some((qb, tb))) = (rigid(a), rigid(b)) else {
        return false;
    };
    (size(a) / size(b) - 1.0).abs() < 1e-2 && ta.distance(tb) < MOVE && qa.angle_between(qb) < TURN
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::DVec3;

    /// A posed limb listed first does not hide what the rest agree on.
    #[test]
    fn late_majority_wins() {
        let at = |x: f64| DMat4::from_translation(DVec3::new(x, 0.0, 0.0));
        let want = at(500.0);
        let binding: Vec<_> = (0..100).map(|i| Some(at(f64::from(i)))).collect();
        let bend = |i: i32| DMat4::from_rotation_z(f64::from(i + 1) * 0.1);
        let posed = (0..100).map(|i| match i {
            0..20 => bend(i) * at(f64::from(i)),
            _ => want * at(f64::from(i)),
        });
        let posed: Vec<_> = posed.collect();
        assert!(near(&choose([DMat4::IDENTITY; 2], &binding, &posed), &want));
    }
}
