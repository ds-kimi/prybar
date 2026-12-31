use glam::DVec3;

use crate::math::across;

const ROUNDS: usize = 300;
const NEAR: f64 = 1e-5;

/// Any number of bones from the origin to `line` (FABRIK): pulled to the
/// goal from the end, back to the origin from the start, until both hold.
pub fn many(mut at: Vec<DVec3>, line: DVec3, hinge: DVec3) -> Vec<DVec3> {
    let long: Vec<f64> = at.windows(2).map(|w| w[0].distance(w[1])).collect();
    let last = at.len() - 1;
    let total: f64 = long.iter().sum();
    let along = line.normalize_or_zero();
    if line.length() >= total {
        for i in 0..last {
            at[i + 1] = at[i] + along * long[i];
        }
        return at;
    }
    loosen(&mut at, total, along, hinge);
    for _ in 0..ROUNDS {
        at[last] = line;
        for i in (0..last).rev() {
            at[i] = at[i + 1] + toward(at[i + 1], at[i]) * long[i];
        }
        at[0] = DVec3::ZERO;
        for i in 0..last {
            at[i + 1] = at[i] + toward(at[i], at[i + 1]) * long[i];
        }
        if at[last].distance(line) < NEAR {
            break;
        }
    }
    at
}

/// A straight row only ever gets pulled along itself: bends it a little,
/// to its usual side.
fn loosen(at: &mut [DVec3], total: f64, along: DVec3, hinge: DVec3) {
    let off = |p: &DVec3| (*p - along * p.dot(along)).length();
    if at.iter().map(off).fold(0.0, f64::max) > total * 0.01 {
        return;
    }
    let side = along.cross(hinge).try_normalize();
    let side = side.unwrap_or_else(|| across(along));
    let last = at.len() - 1;
    for p in &mut at[1..last] {
        *p += side * total * 0.02;
    }
}

fn toward(from: DVec3, to: DVec3) -> DVec3 {
    (to - from).try_normalize().unwrap_or(DVec3::X)
}
