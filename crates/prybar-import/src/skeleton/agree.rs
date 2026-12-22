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
    // trying all would let a file of many skins stall the import. Golden
    // ratio steps, as the first joints may be one posed limb and an even
    // stride may only meet the controls of a (control, deform) pattern.
    let spread = |k: usize| (k as f64 * 0.618_033_988_75).fract() * own.len() as f64;
    let own = (0..32).filter_map(|k| own.get(spread(k) as usize).copied());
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

    /// Posed joints do not hide what the rest agree on, whether they are
    /// listed first or every so often.
    #[test]
    fn majority_wins_wherever_it_is_listed() {
        let at = |x: f64| DMat4::from_translation(DVec3::new(x, 0.0, 0.0));
        let want = at(500.0);
        let limb = |i: usize| i < 20;
        let controls = |i: usize| i.is_multiple_of(3);
        for bent in [&limb as &dyn Fn(usize) -> bool, &controls] {
            let binding: Vec<_> = (0..48).map(|i| Some(at(i as f64))).collect();
            let posed = (0..48).map(|i| match bent(i) {
                true => DMat4::from_rotation_z((i + 1) as f64 * 0.1) * at(i as f64),
                false => want * at(i as f64),
            });
            let posed: Vec<_> = posed.collect();
            let got = choose([DMat4::IDENTITY; 2], &binding, &posed);
            assert!(near(&got, &want));
        }
    }
}
