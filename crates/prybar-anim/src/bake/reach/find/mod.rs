//! The limbs and goals of a spec, their bones found.

mod goal;
mod limb;
pub mod rides;
mod times;
mod tree;

pub use goal::held;

use super::{Limb, Place};
use crate::bake::base::Base;
use crate::bake::names::Names;
use crate::{Error, Spec};
use goal::goal;
use limb::limb;
use prybar_mdl::ir::ModelIr;

/// The limbs a spec bends, each with all its goals.
pub fn all(
    spec: &Spec,
    model: (&ModelIr, &Base<'_>, f64),
    names: &Names<'_>,
) -> Result<Vec<Limb>, Error> {
    let mut out: Vec<(Option<usize>, Limb)> = Vec::new();
    for (i, r) in spec.reach.iter().enumerate() {
        let at = format!("reach[{i}]");
        let end = names.bone(&format!("{at}.bone"), &r.bone)?;
        let root = r.root.as_ref();
        let root = root
            .map(|n| names.bone(&format!("{at}.root"), n))
            .transpose()?;
        let goal = goal((&at, r), end, (model.0, model.2), names)?;
        if let Some(known) = out.iter_mut().find(|l| l.1.end() == end) {
            let other = known.0 != root;
            if other && limb(model, (&at, end, root))?.joints != known.1.joints {
                return Err(Error::spec(at, "bends from another \"root\" than before"));
            }
            known.1.goals.push(goal);
            continue;
        }
        let mut limb = limb(model, (&at, end, root))?;
        limb.goals.push(goal);
        out.push((root, limb));
    }
    let out = out.into_iter().map(|l| in_turn(l.1));
    let out = out.collect::<Result<Vec<Limb>, Error>>()?;
    apart(&out, names).map(|()| out)
}

/// Seconds. What sets out at 0 s from an earlier goal needs that one to be
/// reached first, or it would set out from the base pose.
const SOON: f64 = 1e-9;

/// Sorts the goals of a limb. None sets out before the one before it was
/// reached.
fn in_turn(mut limb: Limb) -> Result<Limb, Error> {
    limb.goals.sort_by(|a, b| a.from.total_cmp(&b.from));
    for i in 1..limb.goals.len() {
        let before = limb.goals[i - 1].from;
        let goal = &mut limb.goals[i];
        if goal.from <= before {
            let why = format!("its bone already reaches for something at {before} s");
            return Err(Error::spec(&*goal.at, why));
        }
        goal.start = goal.start.max(before.max(SOON));
        if let Place::Then(t) = &mut goal.place {
            *t = t.max(SOON);
        }
    }
    for goal in &limb.goals {
        if matches!(goal.place, Place::Then(t) if t > goal.start) {
            let why = format!("is a time after it sets out ({:.3} s)", goal.start);
            return Err(Error::spec(format!("{}.like.t", goal.at), why));
        }
    }
    Ok(limb)
}

/// Two limbs cannot bend the same bone.
fn apart(limbs: &[Limb], names: &Names<'_>) -> Result<(), Error> {
    for (i, a) in limbs.iter().enumerate() {
        for b in &limbs[..i] {
            if let Some(both) = a.members.iter().find(|m| b.members.contains(m)) {
                let name = |i: usize| &names.bones[i].name;
                let (both, other) = (name(*both), name(b.end()));
                let why = format!("bends {both:?}, as the reach of {other:?} does");
                return Err(Error::spec(&*a.goals[0].at, why));
            }
        }
    }
    Ok(())
}
