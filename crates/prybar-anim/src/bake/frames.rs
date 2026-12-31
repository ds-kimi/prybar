use super::hold::Holds;
use super::offset::Around;
use super::plan::Plan;
use crate::math::Rigid;
use crate::Error;
use prybar_scene::pose::parent;

/// Every bone in the model at one time, with and without its keys, and
/// where the base alone has it.
pub struct Placed {
    pub carried: Vec<Rigid>,
    pub world: Vec<Rigid>,
    pub base: Vec<Rigid>,
}

/// Every bone relative to its parent, frame by frame.
pub fn all(plan: &Plan<'_>) -> Result<Vec<Vec<Rigid>>, Error> {
    let mut holds = Holds::new(plan)?;
    let length = plan.length;
    let mut out = Vec::with_capacity(length.frames);
    for i in 0..length.frames {
        // The last frame is the end even when no frame falls on it.
        let end = i + 1 == length.frames;
        let t = (i as f64 / length.fps).min(length.seconds);
        let t = if end { length.seconds } else { t };
        holds.advance(plan, t)?;
        let world = place(plan, &holds, t).world;
        let local = |(i, own): (usize, &Rigid)| match parent(&plan.bones[i], i) {
            Some(p) => world[p].sees(*own),
            None => *own,
        };
        out.push(world.iter().enumerate().map(local).collect());
    }
    Ok(out)
}

/// The whole model at `t` under the holds there are now.
pub fn place(plan: &Plan<'_>, holds: &Holds, t: f64) -> Placed {
    let local = plan.base.at(t, plan.length.seconds);
    let mut base: Vec<Rigid> = Vec::with_capacity(local.len());
    for (i, own) in local.iter().enumerate() {
        let above = parent(&plan.bones[i], i).map(|p| base[p]);
        base.push(above.unwrap_or(Rigid::IDENTITY).then(*own));
    }
    let mut world = vec![Rigid::IDENTITY; base.len()];
    let mut carried = world.clone();
    for &i in &holds.order {
        let parent = parent(&plan.bones[i], i).map_or(Rigid::IDENTITY, |p| world[p]);
        carried[i] = match &holds.now[i] {
            Some(h) => h.carry(i, (parent, &plan.bones[i]), (&world, &base), t),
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
