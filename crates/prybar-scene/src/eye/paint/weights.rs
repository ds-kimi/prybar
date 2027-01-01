use glam::Vec2;

/// The share of each corner of `p` at `at` (they go on outside), and how
/// many texels outside `at` is.
pub fn weights(p: &[Vec2; 3], area: f32, at: Vec2) -> ([f32; 3], f32) {
    let mut off = 0.0f32;
    let part = [0, 1, 2].map(|k| {
        let (a, b) = (p[(k + 1) % 3], p[(k + 2) % 3]);
        let twice = (b - a).perp_dot(at - a);
        off = off.max(-twice * area.signum() / (b - a).length().max(1e-6));
        twice / area
    });
    (part, off)
}
