mod fit;

use glam::DVec3;

use super::{Chain, Unfit};
use fit::fit;

impl Chain {
    /// `at` with every bone as long as it is, which steps only come close to
    /// when it is pulled hard, and which of its pins do not fit it.
    pub fn exact(&self, at: &[DVec3], pins: &[Option<DVec3>], long: &[f64]) -> (Vec<DVec3>, Unfit) {
        let mut at = at.to_vec();
        let held = self.hold(&mut at, pins);
        let mut out = at.clone();
        let short = fit(&mut out, &held, long);
        let (first, last) = held.first().zip(held.last()).unwrap_or((&0, &0));
        let way = |to: DVec3, from: DVec3| (to - from).normalize_or(DVec3::NEG_Z);
        for i in (0..*first).rev() {
            out[i] = self.laid(out[i + 1], way(at[i], at[i + 1]), long[i]);
        }
        for i in *last..long.len() {
            out[i + 1] = self.laid(out[i], way(at[i + 1], at[i]), long[i]);
        }
        (out, short)
    }

    /// Puts pinned bones on their pins, and says which they are, in order.
    fn hold(&self, at: &mut [DVec3], pins: &[Option<DVec3>]) -> Vec<usize> {
        let pins = self.pins.iter().zip(pins);
        let pins = pins.filter_map(|(p, pos)| Some((p.on, (*pos)?)));
        let mut held: Vec<usize> = pins.map(|(i, pos)| (at[i] = pos, i).1).collect();
        held.sort_unstable();
        held.dedup();
        held
    }

    /// The end of a bone from `from` along `way`. One that would go through
    /// the floor lies on it instead.
    fn laid(&self, from: DVec3, way: DVec3, long: f64) -> DVec3 {
        let to = from + way * long;
        if to.z >= self.floor {
            return to;
        }
        let down = (self.floor - from.z).clamp(-long, long);
        let flat = DVec3::new(way.x, way.y, 0.0).normalize_or(DVec3::X);
        from + flat * (long * long - down * down).max(0.0).sqrt() + DVec3::Z * down
    }
}
