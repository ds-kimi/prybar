use super::ease::eased;
use super::plan::Plan;
use crate::math::{angle, slerp, Rigid};
use crate::spec::{Ease, End};
use glam::{DQuat, DVec3};

/// The part at the end in which what is left is made up for.
const LAST: f64 = 0.25;

/// Makes the end what the spec says it is: the base pose, or the first
/// frame of a loop. Keys already go there; bones that were let go, or a
/// base that does not end as it starts, may not. Tells when that shows.
pub fn settle(plan: &Plan<'_>, frames: &mut [Vec<Rigid>]) -> Option<String> {
    let seconds = plan.length.seconds;
    let goal = match (plan.looping, plan.end) {
        (true, _) => frames.first()?.clone(),
        (_, End::Base) => plan.base.at(seconds, seconds),
        _ => return None,
    };
    let end = frames.last()?.clone();
    let window = LAST.min(seconds / 4.0);
    let mut worst: Option<(usize, f64, f64)> = None;
    for (i, (is, goal)) in end.iter().zip(&goal).enumerate() {
        let (gap, turn) = (
            goal.pos - is.pos,
            (goal.rot * is.rot.conjugate()).normalize(),
        );
        let off = (gap.length(), angle(turn));
        if off.0 < 1e-9 && off.1 < 1e-6 {
            continue;
        }
        ease_in(frames, i, (gap, turn), window * plan.length.fps);
        if (off.0 > 0.01 || off.1 > 0.1) && worst.is_none_or(|w| off.0 + off.1 > w.1 + w.2) {
            worst = Some((i, off.0, off.1));
        }
    }
    let (i, units, deg) = worst?;
    Some(told(&plan.bones[i].name, (units, deg), window))
}

fn told(name: &str, (units, deg): (f64, f64), window: f64) -> String {
    format!(
        "{name:?} is {units:.2} units and {deg:.1} degrees off at the end, more than any other \
         bone, and is brought back in the last {window:.2} s. Bring it there with keys, or with \
         \"seat\" when it follows another bone"
    )
}

/// Adds `gap` and `turn` to bone `i`, all of it at the end and none
/// before the last `window` frames.
fn ease_in(frames: &mut [Vec<Rigid>], i: usize, (gap, turn): (DVec3, DQuat), window: f64) {
    for (left, frame) in frames.iter_mut().rev().enumerate() {
        let k = 1.0 - left as f64 / window;
        if k <= 0.0 {
            break;
        }
        let k = eased(Ease::InOut, k);
        frame[i].pos += gap * k;
        frame[i].rot = (slerp(DQuat::IDENTITY, turn, k) * frame[i].rot).normalize();
    }
}
