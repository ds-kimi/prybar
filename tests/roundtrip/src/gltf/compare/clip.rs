use super::{MOVE, TURN};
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
    let ok = moved < MOVE && turned < TURN && (a.seconds - b.seconds).abs() < 1e-3;
    (!ok).then(|| {
        format!(
            "animation {}: {} keys {:.3}s -> {} keys {:.3}s, moved {moved:.5}, turned {turned:.5}",
            a.name, a.keys, a.seconds, b.keys, b.seconds
        )
    })
}

/// Largest gap at any key of `a`: radians for rotations, else units.
/// `None` when a track is empty or changed type.
fn drift(a: &Track, b: &Track) -> Option<f64> {
    if a.width != b.width || a.times.is_empty() {
        return None;
    }
    let mut worst = 0.0f64;
    for &t in &a.times {
        let (x, y) = (a.sample(t)?, b.sample(t)?);
        worst = worst.max(if a.width == 4 {
            let q = |v: &[f64]| DQuat::from_slice(v).normalize();
            // q and -q are the same turn. The difference, not acos: that
            // one cannot tell apart turns below 1e-8 from its own error.
            let (p, q) = (q(&x), q(&y));
            2.0 * (p - q).length().min((p + q).length())
        } else {
            let far = x.iter().zip(&y).map(|(p, q)| (p - q).abs());
            far.fold(0.0, f64::max)
        });
    }
    Some(worst)
}
