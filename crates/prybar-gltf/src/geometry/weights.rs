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

/// Drops bones past the skeleton and broken weights, merges repeated
/// bones (glTF forbids a joint twice) and normalizes so the sum is one.
/// A vertex with nothing usable follows bone 0, as Source's own fallback.
fn one(w: &[(u8, f32)], bones: usize) -> ([u8; 4], [f32; 4]) {
    let mut joints = [0u8; 4];
    let mut weights = [0f32; 4];
    let mut used = 0;
    for &(bone, weight) in w {
        if usize::from(bone) >= bones || !(weight.is_finite() && weight > 0.0) {
            continue;
        }
        match joints[..used].iter().position(|&j| j == bone) {
            Some(k) => weights[k] += weight,
            None if used < 4 => {
                (joints[used], weights[used]) = (bone, weight);
                used += 1;
            }
            None => {}
        }
    }
    let total: f32 = weights[..used].iter().sum();
    if used == 0 || !(total.is_finite() && total > 1e-6) {
        return ([0; 4], [1.0, 0.0, 0.0, 0.0]);
    }
    for x in &mut weights[..used] {
        *x /= total;
    }
    // The last weight takes the rounding error so the sum is one exactly.
    weights[used - 1] = (1.0 - weights[..used - 1].iter().sum::<f32>()).max(0.0);
    (joints, weights)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weights_are_cleaned_and_normalized() {
        let (j, w) = one(
            &[(1, 0.5), (1, 0.25), (9, 0.5), (2, f32::NAN), (0, 0.25)],
            3,
        );
        assert_eq!(j, [1, 0, 0, 0]);
        assert_eq!(w[0] + w[1], 1.0);
        assert_eq!(one(&[], 3), ([0; 4], [1.0, 0.0, 0.0, 0.0]));
        assert_eq!(one(&[(5, 1.0)], 3).1, [1.0, 0.0, 0.0, 0.0]);
    }
}
