use glam::{DQuat, DVec3};

use super::ease::eased;
use super::frames::on_parents;
use super::hold::{holder, seen, Holds};
use super::names::Space;
use super::plan::Plan;
use crate::math::{angle, slerp, Rigid};
use crate::spec::{Ease, End};

/// The part at the end in which what is left is made up for.
const LAST: f64 = 0.25;

/// Makes the end what the spec says it is: the base pose, or the first
/// frame of a loop. Keys already go there; bones that were let go, or a
/// base that does not end as it starts, may not. Tells when that shows.
/// `frames` are in the model. Each bone is moved on what holds it, so a
/// gun stays in the hand that is brought back.
pub fn settle(plan: &Plan<'_>, frames: &mut [Vec<Rigid>], holds: &Holds) -> Option<String> {
    let seconds = plan.length.seconds;
    let goal = match (plan.looping, plan.end) {
        (true, _) => frames.first()?.clone(),
        (_, End::Base) => on_parents(plan.bones, &plan.base.at(seconds, seconds)),
        _ => return None,
    };
    let end = frames.last()?.clone();
    let window = LAST.min(seconds / 4.0);
    let by = |i: usize| holds.now[i].as_ref().map_or(Space::Parent, |h| h.by);
    let on = |i: usize, world: &[Rigid]| seen(by(i), (i, &plan.bones[i]), world);
    let gaps: Vec<(DVec3, DQuat)> = (0..end.len())
        .map(|i| (on(i, &goal), on(i, &end)))
        .map(|(g, e)| (g.pos - e.pos, (g.rot * e.rot.conjugate()).normalize()))
        .collect();
    let off = |g: &(DVec3, DQuat)| (g.0.length(), angle(g.1));
    if gaps.iter().map(off).all(|o| o.0 < 1e-9 && o.1 < 1e-6) {
        return None;
    }
    for (left, frame) in frames.iter_mut().rev().enumerate() {
        let k = 1.0 - left as f64 / (window * plan.length.fps);
        if k > 0.0 {
            closer(plan, frame, holds, &gaps, eased(Ease::InOut, k));
        }
    }
    let offs = gaps.iter().map(off).enumerate();
    let (i, o) = offs.max_by(|a, b| (a.1 .0 + a.1 .1).total_cmp(&(b.1 .0 + b.1 .1)))?;
    (o.0 > 0.01 || o.1 > 0.1).then(|| told(&plan.bones[i].name, o, window))
}

/// Adds `k` of each gap to one frame, holders first.
fn closer(plan: &Plan<'_>, frame: &mut [Rigid], holds: &Holds, gaps: &[(DVec3, DQuat)], k: f64) {
    let before = frame.to_vec();
    for &i in &holds.order {
        let by = holds.now[i].as_ref().map_or(Space::Parent, |h| h.by);
        let mut own = seen(by, (i, &plan.bones[i]), &before);
        own.pos += gaps[i].0 * k;
        own.rot = slerp(DQuat::IDENTITY, gaps[i].1, k) * own.rot;
        frame[i] = holder(by, (i, &plan.bones[i]), frame).then(own);
    }
}

fn told(name: &str, (units, deg): (f64, f64), window: f64) -> String {
    format!(
        "{name:?} is {units:.2} units and {deg:.1} degrees off at the end, more than any other \
         bone, and is brought back in the last {window:.2} s. Bring it there with keys, or with \
         \"seat\" when it follows another bone"
    )
}
