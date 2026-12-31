use std::collections::VecDeque;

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
        let long = |(share, least, seconds): (f64, f64, f64)| {
            let mut all = stretches(&turns, share);
            all.retain(|&(a, b, far)| far >= least && (b - a) as f64 / clip.fps >= seconds);
            all.retain(|&(a, b, _)| !flies(&free[a..=b], clip.fps));
            let most = all.into_iter().max_by(|a, b| a.2.total_cmp(&b.2))?;
            Some((most.0, most.2))
        };
        if let Some((a, far)) = EVEN.into_iter().find_map(long) {
            let what = (Check::EvenSpeed, (i, a));
            out.push(found((k, clip), what.0, what.1, (far, "degrees"), hint));
        }
    }
    out
}

/// All steps `a..b`, as long as can be, of which none is slower than `share`
/// of the fastest, and how far they go. The slowest and the fastest so far
/// are kept in order, so a long clip costs no more than its length.
fn stretches(steps: &[f64], share: f64) -> Vec<(usize, usize, f64)> {
    let (mut low, mut high) = (VecDeque::new(), VecDeque::new());
    let (mut out, mut a, mut far) = (Vec::new(), 0, 0.0);
    for (b, &s) in steps.iter().enumerate() {
        while low.back().is_some_and(|&i: &usize| steps[i] >= s) {
            low.pop_back();
        }
        while high.back().is_some_and(|&i: &usize| steps[i] <= s) {
            high.pop_back();
        }
        low.push_back(b);
        high.push_back(b);
        let whole = (a, b, far);
        while steps[low[0]] < share * steps[high[0]] {
            far -= steps[a];
            a += 1;
            low.pop_front_if(|i| *i < a);
            high.pop_front_if(|i| *i < a);
        }
        if a > whole.0 {
            out.push(whole);
        }
        far += s;
    }
    out.push((a, steps.len(), far));
    out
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
