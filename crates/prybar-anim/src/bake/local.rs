use prybar_mdl::ir::Bone;
use prybar_scene::pose::parent;

use crate::math::Rigid;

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
