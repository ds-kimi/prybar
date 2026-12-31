use super::split::{off, Tolerance};
use super::{Span, Time};
use crate::math::Rigid;
use crate::Clip;

/// Still to the eye, for any bone and all of the time.
const STILL: Tolerance = Tolerance {
    units: 0.25,
    degrees: 1.5,
};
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
    let (mut pauses, mut a) = (Vec::new(), 0);
    while a < from {
        let still = (a + 1..=from).take_while(|&f| apart(&w[a], &w[f]) < 1.0);
        let b = still.last().unwrap_or(a);
        if (b - a) as f64 >= least {
            pauses.push(time.span(a, b));
        }
        a = b.max(a + 1);
    }
    (pauses, settle)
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
