use glam::DMat4;

use crate::space::rigid;

/// How far a joint's node may sit from its bind pose, in Source units
/// and radians. Blender alone moves some by 0.0115 and 0.0024.
const MOVE: f64 = 0.02;
const TURN: f64 = 4e-3;
/// How many joints get to propose a placement.
const SAMPLE: usize = 32;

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
    // When many joints agree, a sample across the list holds one of them;
    // trying all would let a file of many skins stall the import. Hashed
    // positions, as joints are listed in patterns: a posed limb first, or
    // a control before each deform joint, which regular steps can follow.
    let hash = |k: usize| (k as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    let mix = |h: u64| (h ^ (h >> 29)).wrapping_mul(0xBF58_476D_1CE4_E5B9) >> 33;
    let any = |k: usize| mix(hash(k)) as usize % own.len().max(1);
    let few = own.len() <= SAMPLE;
    let own = (0..SAMPLE).filter_map(|k| own.get(if few { k } else { any(k) }).copied());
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
        let bent: [fn(usize) -> bool; 3] =
            [|i| i < 20, |i| i.is_multiple_of(2), |i| i.is_multiple_of(3)];
        for (n, bent) in [48, 68, 100, 178, 267, 534]
            .into_iter()
            .flat_map(|n| bent.map(|b| (n, b)))
        {
            let binding: Vec<_> = (0..n).map(|i| Some(at(i as f64))).collect();
            let posed = (0..n).map(|i| match bent(i) {
                true => DMat4::from_rotation_z((i + 1) as f64 * 0.1) * at(i as f64),
                false => want * at(i as f64),
            });
            let posed: Vec<_> = posed.collect();
            let got = choose([DMat4::IDENTITY; 2], &binding, &posed);
            assert!(near(&got, &want), "{n} joints");
        }
    }
}
