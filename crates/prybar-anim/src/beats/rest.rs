use super::split::{off, Tolerance};
use super::{Span, Time};
use crate::math::Rigid;
use crate::Clip;

/// Still to the eye, for any bone and all of the time.
const STILL: Tolerance = Tolerance {
    units: 0.25,
    degrees: 1.5,
};
/// Times that a second, below which it is no motion but a drift.
const SLOW: f64 = 2.0;
/// Seconds a pause has at least.
const SHORT: f64 = 0.1;

type Frame = [Rigid];

/// How far the bone that is farthest off is off. Places are seen from the
/// model, so a small turn at the shoulder counts at the hand.
fn apart(a: &Frame, b: &Frame) -> f64 {
    let each = a.iter().zip(b).map(|(a, b)| STILL.over(a, b));
    each.fold(0.0, f64::max)
}

/// Where nothing moves, and the end from where everything is in place.
pub(super) fn rest(clip: &Clip, time: &Time) -> (Vec<Span>, Option<Span>) {
    let w = &clip.world;
    let last = w.len().saturating_sub(1);
    let least = (SHORT * clip.fps).max(1.0);
    let off = (0..last).rev().find(|&f| apart(&w[f], &w[last]) >= 1.0);
    let from = off.map_or(0, |f| f + 1);
    let settle = ((last - from) as f64 >= least && from > 0).then(|| time.span(from, last));
    // Still all the way: one pause instead of an end that is reached.
    let pauses = pauses(clip, if from == 0 { last } else { from });
    let long = pauses.into_iter().filter(|p| (p.1 - p.0) as f64 >= least);
    (long.map(|p| time.span(p.0, p.1)).collect(), settle)
}

/// Runs of slow frames up to `end` that also lead nowhere: slow motion that
/// goes on is one.
fn pauses(clip: &Clip, end: usize) -> Vec<(usize, usize)> {
    let w = &clip.world;
    let slow = |f: usize| apart(&w[f], &w[f + 1]) * clip.fps < SLOW;
    let mut runs: Vec<(usize, usize)> = Vec::new();
    for f in (0..end).filter(|&f| slow(f)) {
        match runs.last_mut() {
            Some(r) if r.1 == f => r.1 = f + 1,
            _ => runs.push((f, f + 1)),
        }
    }
    runs.retain(|r| apart(&w[r.0], &w[r.1]) < 1.0);
    runs
}

/// Whether the last pose is the first one again.
pub(super) fn returns(clip: &Clip) -> bool {
    let ends = clip.world.first().zip(clip.world.last());
    ends.is_none_or(|(a, b)| {
        a.iter()
            .zip(b)
            .all(|(a, b)| off(a, b).0 < 0.5 && off(a, b).1 < 3.0)
    })
}
