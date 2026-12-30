use glam::Vec3;

/// The point of a triangle closest to `p`: straight below it when that
/// falls inside, else on the closest side.
pub fn closest([a, b, c]: [Vec3; 3], p: Vec3) -> Vec3 {
    let n = (b - a).cross(c - a);
    let side = |a: Vec3, b: Vec3| (b - a).cross(p - a).dot(n) >= 0.0;
    if n.length_squared() > 0.0 && side(a, b) && side(b, c) && side(c, a) {
        let n = n.normalize_or_zero();
        return p - n * (p - a).dot(n);
    }
    let on = |a: Vec3, b: Vec3| {
        let d = b - a;
        let t = (p - a).dot(d) / d.length_squared().max(1e-12);
        a + d * t.clamp(0.0, 1.0)
    };
    let best = |x: Vec3, y: Vec3| match x.distance_squared(p) <= y.distance_squared(p) {
        true => x,
        false => y,
    };
    best(best(on(a, b), on(b, c)), on(c, a))
}
