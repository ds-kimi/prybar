use serde::Serialize;

use super::split::Tolerance;
use super::{round, Span, Time};
use crate::known::loose;
use crate::math::Rigid;
use crate::rig::Role;
use crate::{Clip, Known};

/// How much two things may slip and still hold together.
const SLIP: Tolerance = Tolerance {
    units: 0.35,
    degrees: 6.0,
};
/// Seconds; anything passes by at the same distance for a moment.
const SHORT: f64 = 0.12;

/// `part` keeps its place on `by`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Grip {
    pub part: String,
    pub by: String,
    #[serde(flatten)]
    pub span: Span,
    /// Units between the two.
    pub distance: f64,
}

/// Who carries each loose part, in order of time.
pub(super) fn held(k: &Known, clip: &Clip, time: &Time) -> Vec<Grip> {
    let hands = k.with_role(Role::Hand);
    let mut out = Vec::new();
    for l in loose(k) {
        // The hand known to carry it comes first among equals.
        let usual = l.hand.iter().chain(&hands);
        for &part in std::iter::once(&l.head).chain(&l.parts) {
            let lead = (part != l.head).then_some(l.head);
            let by: Vec<(usize, Vec<Rigid>)> = (lead.iter().chain(usual.clone()))
                .map(|&b| (b, clip.seen(part, Some(b))))
                .collect();
            let mut found = Vec::new();
            longest(&by, (0, clip.world.len()), clip.fps, &mut found);
            let name = |i: usize| k.rig.bones[i].name.clone();
            let grip = |(b, from, till): (usize, usize, usize)| Grip {
                part: name(part),
                by: name(by[b].0),
                span: time.span(from, till),
                distance: round(by[b].1[(from + till) / 2].pos.length(), 100.0),
            };
            out.extend(found.into_iter().map(grip));
        }
    }
    out
}

/// The longest time something holds the part in frames `a..b`, and then the
/// same before and after it. The first of equals: what leads the group.
fn longest(
    by: &[(usize, Vec<Rigid>)],
    (a, b): (usize, usize),
    fps: f64,
    out: &mut Vec<(usize, usize, usize)>,
) {
    let mut best: Option<(usize, usize, usize)> = None;
    for (n, (_, seen)) in by.iter().enumerate() {
        for from in a..b {
            // No later start can be longer.
            if best.is_some_and(|w| b - from <= w.2 - w.1 + 1) {
                break;
            }
            let same = |f: &usize| SLIP.over(&seen[from], &seen[*f]) < 1.0;
            let till = (from..b).take_while(same).last().unwrap_or(from);
            if best.is_none_or(|w| till - from > w.2 - w.1) {
                best = Some((n, from, till));
            }
        }
    }
    let long = |w: &(usize, usize, usize)| (w.2 - w.1) as f64 >= (SHORT * fps).max(2.0);
    if let Some(w) = best.filter(long) {
        longest(by, (a, w.1), fps, out);
        out.push(w);
        longest(by, (w.2 + 1, b), fps, out);
    }
}
