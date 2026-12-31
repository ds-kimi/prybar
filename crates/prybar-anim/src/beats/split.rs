use crate::math::{angle, Rigid};

/// How far a path may be from a straight one: units and degrees.
#[derive(Debug, Clone, Copy)]
pub struct Tolerance {
    pub units: f64,
    pub degrees: f64,
}

/// Share of the whole motion that is still the same beat.
const SHARE: f64 = 0.12;
/// Below this nothing is said to move.
pub const LEAST: Tolerance = Tolerance {
    units: 0.3,
    degrees: 3.0,
};

impl Tolerance {
    /// What counts as a change on a path that goes this far from its start.
    pub fn of(path: &[Rigid]) -> (Self, Tolerance) {
        let mut most = Tolerance {
            units: 0.0,
            degrees: 0.0,
        };
        for p in path {
            let (units, degrees) = off(&path[0], p);
            most.units = most.units.max(units);
            most.degrees = most.degrees.max(degrees);
        }
        let own = Tolerance {
            units: (most.units * SHARE).max(LEAST.units),
            degrees: (most.degrees * SHARE).max(LEAST.degrees),
        };
        (own, most)
    }

    /// 1 is just too much.
    pub fn over(&self, a: &Rigid, b: &Rigid) -> f64 {
        let (units, degrees) = off(a, b);
        (units / self.units).max(degrees / self.degrees)
    }
}

/// Units and degrees between two places.
pub fn off(a: &Rigid, b: &Rigid) -> (f64, f64) {
    (a.pos.distance(b.pos), angle(a.rot.conjugate() * b.rot))
}

/// The frames between which `path` goes evenly enough: close to the keys
/// an animator would have set.
pub fn keys(path: &[Rigid], t: Tolerance) -> Vec<usize> {
    let mut out = vec![0];
    let mut todo = vec![(0, path.len().saturating_sub(1))];
    while let Some((a, b)) = todo.pop() {
        let even = |f: usize| {
            let k = (f - a) as f64 / (b - a) as f64;
            t.over(&path[a].toward(path[b], k), &path[f])
        };
        let far = (a + 1..b).map(|f| (f, even(f)));
        let far = far.max_by(|x, y| x.1.total_cmp(&y.1));
        match far.filter(|f| f.1 > 1.0) {
            // The earlier half is on top, so they come out in order.
            Some((f, _)) => todo.extend([(f, b), (a, f)]),
            None if b > a => out.push(b),
            None => {}
        }
    }
    out
}
