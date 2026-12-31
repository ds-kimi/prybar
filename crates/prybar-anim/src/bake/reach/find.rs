use super::goal::goal;
use super::limb::limb;
use super::{Limb, Place};
use crate::bake::base::Base;
use crate::bake::names::Names;
use crate::{Error, Spec};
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
        let root = root.map(|n| names.bone(&format!("{at}.root"), n));
        let root = root.transpose()?;
        let goal = goal((&at, r), end, (model.0, model.2), names)?;
        if let Some(known) = out.iter_mut().find(|l| l.1.end() == end) {
            if known.0 != root {
                let why = format!("{:?} bends from another \"root\" elsewhere", r.bone);
                return Err(Error::spec(at, why));
            }
            known.1.goals.push(goal);
            continue;
        }
        let mut limb = limb(model, (&at, end, root))?;
        limb.goals.push(goal);
        out.push((root, limb));
    }
    let mut out: Vec<Limb> = out.into_iter().map(|l| l.1).collect();
    out.iter_mut().try_for_each(in_turn)?;
    apart(&out, names)?;
    Ok(out)
}

/// Sorts the goals of a limb. None sets out before the one before it was
/// reached.
fn in_turn(limb: &mut Limb) -> Result<(), Error> {
    limb.goals.sort_by(|a, b| a.from.total_cmp(&b.from));
    for i in 1..limb.goals.len() {
        let before = limb.goals[i - 1].from;
        let goal = &mut limb.goals[i];
        if goal.from <= before {
            let why = format!("its bone already reaches for something at {before} s");
            return Err(Error::spec(&*goal.at, why));
        }
        goal.start = goal.start.max(before);
    }
    for goal in &limb.goals {
        if matches!(goal.place, Place::Then(t) if t > goal.start) {
            let why = format!("is a time after it sets out ({:.3} s)", goal.start);
            return Err(Error::spec(format!("{}.like.t", goal.at), why));
        }
    }
    Ok(())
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
