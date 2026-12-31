use glam::DVec3;

use super::{found, Check, Finding};
use crate::known::carriers;
use crate::math::{angle, Rigid};
use crate::{Clip, Known};

/// How slow the slowest frame of an even stretch may be against its fastest,
/// how far the stretch has to turn in degrees, and for how many seconds. The
/// second is what a `linear` key looks like.
const EVEN: [(f64, f64, f64); 2] = [(0.8, 400.0, 0.3), (0.92, 170.0, 0.35)];

/// A long turn at one speed, by something a hand, a body or a spring moves.
pub fn even(k: &Known, clip: &Clip, _: Option<usize>) -> Vec<Finding> {
    // A wheel in a loop runs, and has to.
    if clip.looping {
        return Vec::new();
    }
    let hint = "turns this far at one speed, like a machine: let it speed up and slow down, more on one side than on the other";
    let mut out = Vec::new();
    for (i, on) in carriers(k).into_iter().enumerate() {
        // Gravity shows in the model, whatever it follows.
        let (path, free) = (clip.seen(i, on), clip.seen(i, None));
        let turns = path.windows(2);
        let turns: Vec<f64> = turns
            .map(|w| angle(w[0].rot.conjugate() * w[1].rot))
            .collect();
        let long = |e: (f64, f64, f64)| {
            let (a, b, far) = stretch(&turns, e.0);
            let enough = far >= e.1 && (b - a) as f64 / clip.fps >= e.2;
            (enough && !flies(&free[a..=b], clip.fps)).then_some((a, far))
        };
        if let Some((a, far)) = EVEN.into_iter().find_map(long) {
            let what = (Check::EvenSpeed, (i, a));
            out.push(found((k, clip), what.0, what.1, (far, "degrees"), hint));
        }
    }
    out
}

/// The steps `a..b` that go furthest while none is slower than `share` of the
/// fastest, and how far.
fn stretch(steps: &[f64], share: f64) -> (usize, usize, f64) {
    let mut best = (0, 0, 0.0);
    for a in 0..steps.len() {
        let (mut low, mut high, mut far) = (f64::MAX, 0.0f64, 0.0);
        for (b, &s) in steps.iter().enumerate().skip(a) {
            (low, high) = (low.min(s), high.max(s));
            if low < share * high {
                break;
            }
            far += s;
            if far > best.2 {
                best = (a, b + 1, far);
            }
        }
    }
    best
}

/// What is thrown keeps its turn: it falls, faster by the same all the way.
fn flies(path: &[Rigid], fps: f64) -> bool {
    let (n, half) = (path.len() - 1, (path.len() - 1) / 2);
    if half < 2 {
        return false;
    }
    let pull = |a: usize, b: usize| {
        let m = (a + b) / 2;
        let speed = |a: usize, b: usize| (path[b].pos - path[a].pos) * fps / (b - a) as f64;
        (speed(m, b) - speed(a, m)) * 2.0 * fps / (b - a) as f64
    };
    let (first, last) = (pull(0, half), pull(half, n));
    let mean: DVec3 = (first + last) / 2.0;
    mean.z < -50.0 && first.distance(last) < 0.35 * mean.length()
}
