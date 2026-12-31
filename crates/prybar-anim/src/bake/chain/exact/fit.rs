use glam::DVec3;

use crate::bake::chain::Unfit;
use crate::bake::reach::many;

/// The part of its length a bone may be off before it is put right.
const OFF: f64 = 0.001;

/// Puts lengths right between the bones `held`, and says which two fit worst.
/// Those stay on their pins.
pub fn fit(at: &mut [DVec3], held: &[usize], long: &[f64]) -> Unfit {
    let mut worst = Unfit::default();
    for w in held.windows(2) {
        let (at, long) = (&mut at[w[0]..=w[1]], &long[w[0]..w[1]]);
        let far = at[0].distance(at[at.len() - 1]);
        let all: f64 = long.iter().sum();
        let longest = long.iter().copied().fold(0.0, f64::max);
        // However the others fold, the longest one reaches past them.
        let (apart, close) = (far - all, 2.0 * longest - all - far);
        let wrong = apart.max(close);
        if wrong > worst.by {
            worst = Unfit {
                by: wrong,
                close: close > apart,
                pins: [w[0], w[1]],
            };
        }
        if wrong < 0.0 && off(at, long) {
            between(at, long);
        }
    }
    worst
}

/// Puts lengths right without moving either end. Almost straight, a row comes
/// to its end only slowly: what is left then is shared by all.
fn between(at: &mut [DVec3], long: &[f64]) {
    let (from, line) = (at[0], at[at.len() - 1] - at[0]);
    let row = at.iter().map(|p| *p - from).collect();
    let row = many(row, long, line, DVec3::ZERO);
    let left = line - row.last().copied().unwrap_or(line);
    let each = left / long.len().max(1) as f64;
    let row = row.into_iter().enumerate();
    let row = row.map(|(i, p)| from + p + each * i as f64);
    at.iter_mut().zip(row).for_each(|(o, p)| *o = p);
}

fn off(at: &[DVec3], long: &[f64]) -> bool {
    let bones = at.windows(2).zip(long);
    let mut offs = bones.map(|(w, long)| (w[0].distance(w[1]) - long).abs() > long * OFF);
    offs.any(|off| off)
}
