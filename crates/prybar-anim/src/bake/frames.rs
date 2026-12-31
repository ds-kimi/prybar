use super::hold::Holds;
use super::key::Around;
use super::local::on_parents;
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
    /// `world` without any limb bent.
    pub own: Vec<Rigid>,
    /// How far the end of each limb is from where it is wanted.
    pub missed: Vec<f64>,
}

impl Placed {
    /// The pose in which bone `i` is taken or let go: before its keys, which
    /// stay on top whoever holds it. One that is let go is back on its
    /// parent, so both are as they are without their limb being bent.
    pub fn taken(&self, i: usize, taken: bool) -> Vec<Rigid> {
        let mut world = if taken { &self.world } else { &self.own }.clone();
        world[i] = world[i].then(self.own[i].sees(self.carried[i]));
        world
    }
}

/// The whole animation, and what is left at its end.
pub struct Made {
    /// Every bone in the model, frame by frame.
    pub frames: Vec<Vec<Rigid>>,
    /// Who holds what at the end.
    pub holds: Holds,
    /// The first and the last pose without any limb bent.
    pub ends: [Vec<Rigid>; 2],
    /// The furthest each limb was off its goal, and when.
    pub most: Vec<(f64, f64)>,
}

pub fn all(plan: &Plan<'_>) -> Result<Made, Error> {
    let mut holds = Holds::new(plan)?;
    let length = plan.length;
    let mut frames = Vec::with_capacity(length.frames);
    let mut most = vec![(0.0, 0.0); plan.limbs.len()];
    let mut ends = [Vec::new(), Vec::new()];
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
        frames.push(placed.world);
        ends[usize::from(i > 0)] = placed.own;
    }
    Ok(Made {
        frames,
        holds,
        ends,
        most,
    })
}

/// The whole model at `t` under the holds there are now.
pub fn place(plan: &Plan<'_>, holds: &Holds, t: f64) -> Placed {
    let mut local = plan.base.at(t, plan.length.seconds);
    let base = on_parents(plan.bones, &local);
    plan.hands.iter().for_each(|h| h.shape(&mut local, t));
    let mut world = vec![Rigid::IDENTITY; base.len()];
    let (mut carried, mut own) = (world.clone(), world.clone());
    let mut missed = vec![0.0; plan.limbs.len()];
    for &i in &holds.order {
        let parent = parent(&plan.bones[i], i).map_or(Rigid::IDENTITY, |p| world[p]);
        let held = holds.now[i].as_ref();
        let held = held.map(|h| h.carry(i, &plan.bones[i], (&world, &base), t));
        carried[i] = held.unwrap_or_else(|| parent.then(local[i]));
        world[i] = Around::new(carried[i], parent, &world).keyed(&plan.tracks[i], t);
        plan.closing
            .iter()
            .for_each(|c| c.close((plan, holds), i, &mut world, t));
        own[i] = world[i];
        // The bones of a limb come one after the other, then it bends.
        if let Some(l) = plan.limbs.iter().position(|l| l.last() == i) {
            missed[l] = holds.limbs.now[l].place(&plan.limbs[l], &mut world, &base, t);
        }
    }
    Placed {
        carried,
        world,
        base,
        own,
        missed,
    }
}
