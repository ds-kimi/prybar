use super::hold::Holds;
use super::key::Around;
use super::local::on_parents;
use super::plan::Plan;
use super::reach::{short, Limb, Now};
use crate::math::Rigid;
use crate::Error;
use prybar_scene::pose::parent;

/// Every bone in the model at one time, with and without its keys, and
/// where the base alone has it.
pub struct Placed {
    pub carried: Vec<Rigid>,
    pub world: Vec<Rigid>,
    pub base: Vec<Rigid>,
    /// How far the end of each limb is from where it is wanted.
    pub missed: Vec<f64>,
}

/// What a limb hangs on.
pub fn above(plan: &Plan<'_>, limb: &Limb, world: &[Rigid]) -> Rigid {
    let root = limb.joints[0];
    parent(&plan.bones[root], root).map_or(Rigid::IDENTITY, |p| world[p])
}

/// Every bone in the model, frame by frame, and who holds what at the end.
/// Tells `plan` which limbs are too short.
pub fn all(plan: &mut Plan<'_>) -> Result<(Vec<Vec<Rigid>>, Holds), Error> {
    let mut holds = Holds::new(plan)?;
    let length = plan.length;
    let mut out = Vec::with_capacity(length.frames);
    let mut most = vec![(0.0, 0.0); plan.limbs.len()];
    for i in 0..length.frames {
        // The last frame is the end even when no frame falls on it.
        let end = i + 1 == length.frames;
        let t = (i as f64 / length.fps).min(length.seconds);
        let t = if end { length.seconds } else { t };
        holds.advance(plan, t)?;
        let placed = place(plan, &holds, t);
        for (most, now) in most.iter_mut().zip(placed.missed) {
            *most = if now > most.0 { (now, t) } else { *most };
        }
        out.push(placed.world);
    }
    let short = short(plan, &most);
    plan.warnings.extend(short);
    Ok((out, holds))
}

/// The whole model at `t` under the holds there are now.
pub fn place(plan: &Plan<'_>, holds: &Holds, t: f64) -> Placed {
    let mut local = plan.base.at(t, plan.length.seconds);
    let base = on_parents(plan.bones, &local);
    plan.hands.iter().for_each(|h| h.shape(&mut local, t));
    let mut world = vec![Rigid::IDENTITY; base.len()];
    let mut carried = world.clone();
    let mut missed = vec![0.0; plan.limbs.len()];
    for &i in &holds.order {
        let parent = parent(&plan.bones[i], i).map_or(Rigid::IDENTITY, |p| world[p]);
        let held = holds.now[i].as_ref();
        let held = held.map(|h| h.carry(i, &plan.bones[i], (&world, &base), t));
        carried[i] = held.unwrap_or_else(|| parent.then(local[i]));
        let around = Around {
            carried: carried[i],
            parent,
            world: &world,
        };
        world[i] = around.keyed(&plan.tracks[i], t);
        // The bones of a limb come one after the other, then it bends.
        if let Some(l) = plan.limbs.iter().position(|l| l.last() == i) {
            missed[l] = bend(plan, (l, &holds.limbs.now[l]), &mut world, t);
        }
    }
    Placed {
        carried,
        world,
        base,
        missed,
    }
}

/// Bends limb `l` and tells how far its end stays off.
fn bend(plan: &Plan<'_>, (l, now): (usize, &Now), world: &mut [Rigid], t: f64) -> f64 {
    let limb = &plan.limbs[l];
    let above = above(plan, limb, world);
    now.place(limb, world, above, t)
}
