use glam::DVec3;
use prybar_mdl::ir::ModelIr;

use super::rides::rides;
use super::tree::Tree;
use crate::bake::base::Base;
use crate::bake::local::on_parents;
use crate::bake::reach::Limb;
use crate::math::Rigid;
use crate::rig::bones;
use crate::Error;

/// The limb that ends in bone `end` and bends from `root` on, or at the
/// two bones above. `at` is the entry that asks for it.
pub fn limb(
    (ir, base, seconds): (&ModelIr, &Base<'_>, f64),
    (at, end, root): (&str, usize, Option<usize>),
) -> Result<Limb, Error> {
    let tree = Tree::new(ir);
    let joints = tree.joints(at, end, root)?;
    let up = |i: usize| std::iter::successors(Some(i), |&i| tree.parents[i]);
    let on = |i: usize| up(end).any(|u| u == i) && up(i).any(|u| u == joints[0]);
    // Those of another limb further down are not of this one.
    let shares = |i: usize| {
        let free = tree.twist[i] && ir.bones[i].procedural.is_none() && !on(i);
        let holder = up(i).find(|&u| !tree.twist[u]);
        free && holder.is_some_and(|u| u != end && on(u))
    };
    let members = (0..ir.bones.len()).filter(|&i| on(i) || shares(i));
    let members: Vec<usize> = members.collect();
    Ok(Limb {
        hinge: hinge(ir, base, seconds, &joints),
        rides: rides(&bones::place(ir, &[]), &joints, &members, shares),
        members,
        joints,
        goals: Vec::new(),
    })
}

/// The axis the joints bend around most in the base and at rest, seen from
/// the first of them. Zero for a limb that is always straight.
fn hinge(ir: &ModelIr, base: &Base<'_>, seconds: f64, joints: &[usize]) -> DVec3 {
    let bent = |world: Vec<Rigid>| {
        let at = |n: usize| world[joints[n]].pos;
        let first = at(1) - at(0);
        let normal = first.cross(at(joints.len() - 1) - at(1));
        world[joints[0]].rot.conjugate() * normal
    };
    let times =
        (0..16).map(|n| on_parents(&ir.bones, &base.at(seconds * f64::from(n) / 15.0, seconds)));
    let all: DVec3 = times.map(bent).sum();
    let axis = all.normalize_or_zero();
    if axis == DVec3::ZERO {
        bent(bones::place(ir, &[])).normalize_or_zero()
    } else {
        axis
    }
}
