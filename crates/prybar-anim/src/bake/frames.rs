use super::hold::Holds;
use super::offset::Around;
use super::plan::Plan;
use crate::math::Rigid;
use crate::Error;
use prybar_mdl::ir::Bone;
use prybar_scene::pose::parent;

/// Every bone in the model at one time, with and without its keys, and
/// where the base alone has it.
pub struct Placed {
    pub carried: Vec<Rigid>,
    pub world: Vec<Rigid>,
    pub base: Vec<Rigid>,
}

/// Every bone in the model, frame by frame, and who holds what at the end.
pub fn all(plan: &Plan<'_>) -> Result<(Vec<Vec<Rigid>>, Holds), Error> {
    let mut holds = Holds::new(plan)?;
    let length = plan.length;
    let mut out = Vec::with_capacity(length.frames);
    for i in 0..length.frames {
        // The last frame is the end even when no frame falls on it.
        let end = i + 1 == length.frames;
        let t = (i as f64 / length.fps).min(length.seconds);
        let t = if end { length.seconds } else { t };
        holds.advance(plan, t)?;
        out.push(place(plan, &holds, t).world);
    }
    Ok((out, holds))
}

/// The whole model at `t` under the holds there are now.
pub fn place(plan: &Plan<'_>, holds: &Holds, t: f64) -> Placed {
    let local = plan.base.at(t, plan.length.seconds);
    let base = on_parents(plan.bones, &local);
    let mut world = vec![Rigid::IDENTITY; base.len()];
    let mut carried = world.clone();
    for &i in &holds.order {
        let parent = parent(&plan.bones[i], i).map_or(Rigid::IDENTITY, |p| world[p]);
        carried[i] = match &holds.now[i] {
            Some(h) => h.carry(i, &plan.bones[i], (&world, &base), t),
            None => parent.then(local[i]),
        };
        let around = Around {
            carried: carried[i],
            parent,
            world: &world,
        };
        world[i] = around.keyed(&plan.tracks[i], t);
    }
    Placed {
        carried,
        world,
        base,
    }
}

/// Bones relative to their parents, in the model.
pub fn on_parents(bones: &[Bone], local: &[Rigid]) -> Vec<Rigid> {
    let mut out: Vec<Rigid> = Vec::with_capacity(local.len());
    for (i, own) in local.iter().enumerate() {
        let above = parent(&bones[i], i).map(|p| out[p]);
        out.push(above.unwrap_or(Rigid::IDENTITY).then(*own));
    }
    out
}

/// The other way round.
pub fn under_parents(bones: &[Bone], world: &[Rigid]) -> Vec<Rigid> {
    let own = |(i, own): (usize, &Rigid)| match parent(&bones[i], i) {
        Some(p) => world[p].sees(*own),
        None => *own,
    };
    world.iter().enumerate().map(own).collect()
}
