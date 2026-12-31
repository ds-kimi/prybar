use glam::DVec3;

use super::Chain;
use crate::bake::reach::many;

/// The part of its length a bone may be off before it is put right.
const OFF: f64 = 0.001;

impl Chain {
    /// `at` with every bone as long as it is, which steps only come close to
    /// when it is pulled hard, and how much too short it is for its pins.
    pub fn exact(&self, at: &[DVec3], pins: &[Option<DVec3>], long: &[f64]) -> (Vec<DVec3>, f64) {
        let mut at = at.to_vec();
        let held = self.hold(&mut at, pins);
        let mut out = at.clone();
        let mut short = 0.0f64;
        for w in held.windows(2) {
            let (a, b) = (w[0], w[1]);
            let all: f64 = long[a..b].iter().sum();
            let over = out[a].distance(out[b]) - all;
            short = short.max(over);
            // Pulled apart it is longer: its pins hold it.
            if over < 0.0 && off(&out[a..=b], &long[a..b]) {
                between(&mut out[a..=b], &long[a..b]);
            }
        }
        let (first, last) = held.first().zip(held.last()).unwrap_or((&0, &0));
        let way = |to: DVec3, from: DVec3| (to - from).normalize_or(DVec3::NEG_Z);
        for i in (0..*first).rev() {
            out[i] = out[i + 1] + way(at[i], at[i + 1]) * long[i];
        }
        for i in *last..long.len() {
            out[i + 1] = out[i] + way(at[i + 1], at[i]) * long[i];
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
}

/// Puts lengths right without moving either end.
fn between(at: &mut [DVec3], long: &[f64]) {
    let (from, line) = (at[0], at[at.len() - 1] - at[0]);
    let row = at.iter().map(|p| *p - from).collect();
    let row = many(row, long, line, DVec3::ZERO);
    at.iter_mut().zip(row).for_each(|(o, p)| *o = p + from);
}

fn off(at: &[DVec3], long: &[f64]) -> bool {
    let bones = at.windows(2).zip(long);
    let mut offs = bones.map(|(w, long)| (w[0].distance(w[1]) - long).abs() > long * OFF);
    offs.any(|off| off)
}
