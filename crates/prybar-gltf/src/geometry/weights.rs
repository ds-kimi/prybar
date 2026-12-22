/// JOINTS_0 and WEIGHTS_0 for `count` vertices (missing weight rows count
/// as unweighted).
pub fn all(weights: &[[(u8, f32); 3]], count: usize, bones: usize) -> (Vec<[u8; 4]>, Vec<f32>) {
    let mut joints = Vec::with_capacity(count);
    let mut flat = Vec::with_capacity(count * 4);
    for i in 0..count {
        let (j, w) = one(weights.get(i).map_or(&[][..], |w| &w[..]), bones);
        joints.push(j);
        flat.extend(w);
    }
    (joints, flat)
}

/// Usable `(bone, weight)` pairs: bones past the skeleton and broken
/// weights dropped, repeated bones merged (glTF forbids a joint twice),
/// the `keep` heaviest kept, heaviest first.
fn merge(w: &[(u8, f32)], bones: usize, keep: usize) -> Vec<(u8, f32)> {
    let mut pairs: Vec<(u8, f32)> = Vec::with_capacity(w.len().min(8));
    for &(bone, weight) in w {
        if usize::from(bone) >= bones || !(weight.is_finite() && weight > 0.0) {
            continue;
        }
        match pairs.iter().position(|(j, _)| *j == bone) {
            Some(k) => pairs[k].1 = (pairs[k].1 + weight).min(f32::MAX),
            None => pairs.push((bone, weight)),
        }
    }
    pairs.sort_by(|a, b| b.1.total_cmp(&a.1));
    pairs.truncate(keep);
    pairs
}

/// The `keep` heaviest usable `(bone, weight)` pairs, heaviest first,
/// their sum exactly one. Empty when nothing is usable.
pub fn normalized(w: &[(u8, f32)], bones: usize, keep: usize) -> Vec<(u8, f32)> {
    let mut pairs = merge(w, bones, keep);
    // Scaling by the largest weight first keeps tiny weights and huge
    // ones (whose sum would overflow) usable.
    let top = pairs.iter().map(|p| p.1).fold(0.0, f32::max);
    pairs.iter_mut().for_each(|p| p.1 /= top);
    let total: f32 = pairs.iter().map(|p| p.1).sum();
    // A weight too small to survive normalizing would leave its joint
    // named with a zero weight, which glTF flags.
    pairs.retain(|p| p.1 / total > 0.0);
    pairs.iter_mut().for_each(|p| p.1 /= total);
    // The largest weight takes the rounding error, so the sum is one and
    // no weight can go to zero or below.
    let rest: f32 = pairs.iter().skip(1).map(|p| p.1).sum();
    if let Some(first) = pairs.first_mut() {
        first.1 = 1.0 - rest;
    }
    pairs
}

/// [`normalized`] as one vertex of JOINTS_0 and WEIGHTS_0. A vertex with
/// nothing usable follows bone 0, as Source's own fallback.
pub(super) fn one(w: &[(u8, f32)], bones: usize) -> ([u8; 4], [f32; 4]) {
    let (mut joints, mut weights) = ([0u8; 4], [0f32; 4]);
    weights[0] = 1.0;
    for (k, &(j, x)) in normalized(w, bones, 4).iter().enumerate() {
        (joints[k], weights[k]) = (j, x);
    }
    (joints, weights)
}
