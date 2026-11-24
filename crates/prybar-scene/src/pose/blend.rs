use glam::{Quat, Vec3};
use prybar_mdl::ir::Pose;

/// A hostile file can claim any frame count; past this a clip would only
/// eat memory, so sampling and playback both stop here.
pub const MAX_FRAMES: usize = 4096;

/// The two stored frames around fractional `frame` and how far between
/// them it sits, clamped to `0..len` (infinities to the ends); NaN reads
/// as the first frame.
/// `None` when there are no frames.
pub fn span(frame: f32, len: usize) -> Option<(usize, usize, f32)> {
    let last = len.checked_sub(1)?;
    let f = if frame.is_nan() { 0.0 } else { frame };
    let f = f.clamp(0.0, last as f32);
    let i = (f.floor() as usize).min(last);
    Some((i, (i + 1).min(last), f - i as f32))
}

/// Linear position, shortest-arc rotation; a broken key (non-finite
/// position, degenerate quaternion) falls back to the other side so one
/// bad frame cannot poison its neighbors.
pub fn blend(a: Pose, b: Pose, k: f32) -> Pose {
    let (qa, qb) = (Quat::from_array(a.quat), Quat::from_array(b.quat));
    // The upper bound rejects a huge quat whose length overflows to inf.
    let ok = |q: Quat| q.is_finite() && (1e-8..f32::INFINITY).contains(&q.length_squared());
    let quat = match (ok(qa), ok(qb)) {
        (true, true) => qa.normalize().slerp(qb.normalize(), k),
        (true, false) => qa.normalize(),
        (false, true) => qb.normalize(),
        (false, false) => Quat::IDENTITY,
    };
    let (pa, pb) = (Vec3::from_array(a.position), Vec3::from_array(b.position));
    let position = match (pa.is_finite(), pb.is_finite()) {
        (true, true) => pa.lerp(pb, k),
        (true, false) => pa,
        (false, true) => pb,
        (false, false) => Vec3::ZERO,
    };
    Pose {
        position: position.to_array(),
        quat: quat.to_array(),
    }
}
