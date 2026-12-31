use super::frames::{all, Made};
use super::hold::{seen, Holds};
use super::names::Space;
use super::plan::Plan;
use super::reach::short;
use super::settle::Closing;
use crate::math::Rigid;
use crate::Error;

/// The frames of a plan with their end closed, and what to tell about it.
pub fn finished(plan: &mut Plan<'_>) -> Result<Vec<Vec<Rigid>>, Error> {
    let mut made = all(plan)?;
    let mut told = None;
    // Closed before limbs bend, a planted foot stays where it is.
    if !plan.limbs.is_empty() {
        let [first, end] = &made.ends;
        if let Some(c) = Closing::new(plan, first, end, &made.holds) {
            told = c.told(plan);
            plan.closing = Some(c);
            made = all(plan)?;
        }
    }
    let Made {
        mut frames, holds, ..
    } = made;
    let ends = frames.first().zip(frames.last());
    let left = ends.and_then(|(first, end)| Closing::new(plan, first, end, &holds));
    if let Some(c) = left {
        told = c.told(plan).or(told);
        close(plan, &mut frames, &holds, &c);
    }
    plan.warnings.extend(short(plan, &made.most));
    plan.warnings.extend(told);
    Ok(frames)
}

/// Closes finished frames.
fn close(plan: &Plan<'_>, frames: &mut [Vec<Rigid>], holds: &Holds, c: &Closing) {
    let by = |i: usize| holds.now[i].as_ref().map_or(Space::Parent, |h| h.by);
    for (left, frame) in frames.iter_mut().rev().enumerate() {
        let t = plan.length.seconds - left as f64 / plan.length.fps;
        if !c.open(t, plan.length.seconds) {
            break;
        }
        let before = frame.clone();
        for &i in &holds.order {
            let bone = (i, &plan.bones[i]);
            let own = seen(by(i), bone, &before);
            frame[i] = super::hold::holder(by(i), bone, frame).then(own);
            c.close((plan, holds), i, frame, t);
        }
    }
}
