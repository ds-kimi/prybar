use super::chain::taut;
use super::frames::{all, Made};
use super::hold::{seen, Holds};
use super::names::Space;
use super::plan::Plan;
use super::reach::short;
use super::settle::Closing;
use crate::math::Rigid;
use crate::Error;

/// Seconds a loop is gone through before the round that counts.
const CALM: f64 = 12.0;

/// The frames of a plan with their end closed, and what to tell about it.
pub fn finished(plan: &mut Plan<'_>) -> Result<Vec<Vec<Rigid>>, Error> {
    let mut made = rounds(plan)?;
    let mut told = None;
    // Closed before limbs bend, a planted foot stays where it is.
    if !plan.limbs.is_empty() || !plan.chains.is_empty() {
        let [first, end] = &made.ends;
        if let Some(c) = Closing::new(plan, first, end, &made.holds) {
            told = c.told(plan);
            plan.closing = Some(c);
            made = rounds(plan)?;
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
    plan.warnings.extend(taut(plan, &made.taut));
    plan.warnings.extend(told);
    Ok(frames)
}

/// The whole animation. A loop with chains goes round until they come back
/// to where they were.
fn rounds(plan: &Plan<'_>) -> Result<Made, Error> {
    let mut made = all(plan, None)?;
    if plan.looping && !plan.chains.is_empty() {
        let rounds = (CALM / plan.length.seconds).ceil().clamp(2.0, 60.0);
        for _ in 0..rounds as usize {
            made = all(plan, Some(made.holds.chains))?;
        }
    }
    Ok(made)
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

/// Keeps the most of each, and when it was.
pub fn further(most: &mut [(f64, f64)], now: impl Iterator<Item = f64>, t: f64) {
    for (most, now) in most.iter_mut().zip(now) {
        *most = if now > most.0 { (now, t) } else { *most };
    }
}
