use super::chain::{slipped, Chains, Moving};
use super::finish::further;
use super::hold::Holds;
use super::key::Around;
use super::local::on_parents;
use super::plan::Plan;
use crate::math::Rigid;
use crate::Error;
use glam::DVec3;
use prybar_scene::pose::parent;

/// Every bone in the model at one time, with and without its keys, and
/// where the base alone has it.
pub struct Placed {
    pub carried: Vec<Rigid>,
    pub world: Vec<Rigid>,
    pub base: Vec<Rigid>,
    /// How far keys took bones of a chain, or what those hang on, from where
    /// their neighbors have them.
    pub slip: Vec<DVec3>,
    /// `world` without any limb bent.
    pub own: Vec<Rigid>,
    /// How far the end of each limb is from where it is wanted.
    pub missed: Vec<f64>,
    pub chains: Vec<Option<Moving>>,
}

impl Placed {
    /// Bends the limb and moves the chain whose last bone `i` is. The bones of
    /// one come one after the other, so all of it is there.
    fn bend(&mut self, (plan, holds): (&Plan<'_>, &Holds), i: usize, t: f64) {
        let world = &mut self.world;
        if let Some((l, off)) = holds.limbs.place(plan, i, (world, &self.base), t) {
            self.missed[l] = off;
        }
        if let Some((c, now)) = holds.chains.place(&plan.chains, i, (world, &self.slip), t) {
            self.chains[c] = Some(now);
        }
    }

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
    /// How much too short each chain was for its pins, and when.
    pub taut: Vec<(f64, f64)>,
}

/// `after` is where chains were at the end of the round before.
pub fn all(plan: &Plan<'_>, after: Option<Chains>) -> Result<Made, Error> {
    let mut holds = Holds::new(plan, after)?;
    let length = plan.length;
    let mut frames = Vec::with_capacity(length.frames);
    let mut most = vec![(0.0, 0.0); plan.limbs.len()];
    let mut taut = vec![(0.0, 0.0); plan.chains.len()];
    let mut ends = [Vec::new(), Vec::new()];
    for i in 0..length.frames {
        // The last frame is the end even when no frame falls on it.
        let end = i + 1 == length.frames;
        let t = (i as f64 / length.fps).min(length.seconds);
        let t = if end { length.seconds } else { t };
        holds.advance(plan, t)?;
        let placed = place(plan, &holds, t);
        let short = placed.chains.iter().flatten().map(|c| c.short);
        further(&mut taut, short, t);
        further(&mut most, placed.missed.into_iter(), t);
        frames.push(placed.world);
        holds.chains.now = placed.chains;
        ends[usize::from(i > 0)] = placed.own;
    }
    Ok(Made {
        frames,
        holds,
        ends,
        most,
        taut,
    })
}

/// The whole model at `t` under the holds there are now.
pub fn place(plan: &Plan<'_>, holds: &Holds, t: f64) -> Placed {
    let mut local = plan.base.at(t, plan.length.seconds);
    let base = on_parents(plan.bones, &local);
    plan.hands.iter().for_each(|h| h.shape(&mut local, t));
    let mut now = Placed {
        carried: base.clone(),
        world: base.clone(),
        slip: vec![DVec3::ZERO; base.len()],
        own: base.clone(),
        base,
        missed: vec![0.0; plan.limbs.len()],
        chains: holds.chains.now.clone(),
    };
    for &i in &holds.order {
        let (bone, world) = (&plan.bones[i], &now.world);
        let parent = parent(bone, i).map_or(Rigid::IDENTITY, |p| world[p]);
        let held = holds.now[i].as_ref();
        let held = held.map(|h| h.carry(i, bone, (world, &now.base), t));
        now.carried[i] = held.unwrap_or_else(|| parent.then(local[i]));
        let around = Around::new(now.carried[i], parent, world);
        now.world[i] = around.keyed(&plan.tracks[i], t);
        slipped(&mut now, (plan, holds), i);
        if let Some(c) = &plan.closing {
            c.close((plan, holds), i, &mut now.world, t);
        }
        now.own[i] = now.world[i];
        now.bend((plan, holds), i, t);
    }
    now
}
