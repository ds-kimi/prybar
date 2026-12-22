use super::{BONE_MOVE, TURN};
use crate::gltf::read::{Clip, Track};
use glam::DQuat;

/// Compared at every key of the original, since Blender thins out
/// channels that never change.
pub fn clip((a, b): (&Clip, &Clip)) -> Option<String> {
    let (mut moved, mut turned) = (0.0f64, 0.0f64);
    for (key, track) in &a.tracks {
        let far = b.tracks.get(key).and_then(|other| drift(track, other));
        let Some(far) = far else {
            return Some(format!("animation {}: lost {} {}", a.name, key.0, key.1));
        };
        if track.width == 4 {
            turned = turned.max(far);
        } else {
            moved = moved.max(far);
        }
    }
    let mut added = b.tracks.iter().filter(|(k, _)| !a.tracks.contains_key(*k));
    if let Some((key, _)) = added.find(|(_, t)| !at_rest(t)) {
        return Some(format!(
            "animation {}: {} {} moves now",
            a.name, key.0, key.1
        ));
    }
    let ok = moved < BONE_MOVE && turned < TURN && (a.seconds - b.seconds).abs() < 1e-3;
    (!ok).then(|| {
        format!(
            "animation {}: {} keys {:.3}s -> {} keys {:.3}s, moved {moved:.5}, turned {turned:.5}",
            a.name, a.keys, a.seconds, b.keys, b.seconds
        )
    })
}

/// An added channel may only repeat what the node holds anyway.
fn at_rest(t: &Track) -> bool {
    t.values.chunks(t.width).all(|v| gap(v, &t.rest) < TURN)
}

/// Largest gap at any key of `a` and halfway to the next, where a held
/// key differs from a blended one: radians for rotations, else units.
/// `None` when a track is empty or changed type.
fn drift(a: &Track, b: &Track) -> Option<f64> {
    if a.width != b.width || a.times.is_empty() {
        return None;
    }
    let halfway = a.times.windows(2).map(|w| (w[0] + w[1]) / 2.0);
    let mut worst = 0.0f64;
    for t in a.times.iter().copied().chain(halfway) {
        worst = worst.max(gap(&a.sample(t)?, &b.sample(t)?));
    }
    Some(worst)
}

/// Infinite when either side is not a number: `max` would drop a NaN and
/// a destroyed key would count as unchanged.
fn gap(x: &[f64], y: &[f64]) -> f64 {
    let far = if x.len() == 4 && y.len() == 4 {
        let q = |v: &[f64]| DQuat::from_slice(v).normalize();
        // q and -q are the same turn. The difference, not acos: that
        // one cannot tell apart turns below 1e-8 from its own error.
        let (p, q) = (q(x), q(y));
        2.0 * (p - q).length().min((p + q).length())
    } else {
        x.iter().zip(y).map(|(p, q)| (p - q).abs()).sum()
    };
    if far.is_finite() {
        far
    } else {
        f64::INFINITY
    }
}
