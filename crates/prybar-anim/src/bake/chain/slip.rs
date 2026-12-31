use glam::DVec3;
use prybar_scene::pose::parent;

use crate::bake::frames::Placed;
use crate::bake::hold::Holds;
use crate::bake::names::Space;
use crate::bake::plan::Plan;

/// Notes how far keys took bone `i`, just placed, from where its neighbors in
/// a chain have it. Keys of bones in no chain are to stretch what is between.
pub fn slipped(now: &mut Placed, (plan, holds): (&Plan<'_>, &Holds), i: usize) {
    let on = match holds.now[i].as_ref().map(|h| h.by) {
        Some(Space::Bone(b)) => Some(b),
        Some(_) => None,
        None => parent(&plan.bones[i], i),
    };
    let with = on.map_or(DVec3::ZERO, |b| now.slip[b]);
    let chained = plan.chains.iter().any(|c| c.bones.contains(&i));
    let own = now.world[i].pos - now.carried[i].pos;
    now.slip[i] = with + if chained { own } else { DVec3::ZERO };
}
