use glam::DVec3;
use prybar_mdl::ir::{Bone, ModelIr};
use prybar_scene::pose::parent;

use super::Limb;
use crate::bake::base::Base;
use crate::bake::local::on_parents;
use crate::math::Rigid;
use crate::rig::{bones, Role};
use crate::Error;

/// The bones of a model, as a limb sees them.
struct Tree<'a> {
    bones: &'a [Bone],
    parents: Vec<Option<usize>>,
    /// Only shares the turn of another.
    twist: Vec<bool>,
}

/// The limb that ends in bone `end` and bends from `root` on, or at the
/// two bones above. `at` is the entry that asks for it.
pub fn limb(
    (ir, base, seconds): (&ModelIr, &Base<'_>, f64),
    (at, end, root): (&str, usize, Option<usize>),
) -> Result<Limb, Error> {
    let parents = ir.bones.iter().enumerate().map(|(i, b)| parent(b, i));
    let parents: Vec<Option<usize>> = parents.collect();
    let info = bones::all(ir, &parents, None);
    let tree = Tree {
        bones: &ir.bones,
        twist: info.iter().map(|b| b.role == Some(Role::Twist)).collect(),
        parents,
    };
    let joints = tree.joints(at, end, root)?;
    let up = |i: usize| std::iter::successors(Some(i), |&i| tree.parents[i]);
    let on = |i: usize| up(end).any(|u| u == i) && up(i).any(|u| u == joints[0]);
    // Those of another limb further down are not of this one.
    let shares = |i: usize| {
        let free = tree.twist[i] && ir.bones[i].procedural.is_none() && !on(i);
        let holder = up(i).find(|&u| !tree.twist[u]);
        free && holder.is_some_and(|u| u != end && on(u))
    };
    let all = || 0..ir.bones.len();
    Ok(Limb {
        hinge: hinge(ir, base, seconds, &joints),
        members: all().filter(|&i| on(i) || shares(i)).collect(),
        twists: all().filter(|&i| shares(i)).collect(),
        joints,
        goals: Vec::new(),
    })
}

impl Tree<'_> {
    /// From the first that bends to `end`.
    fn joints(&self, at: &str, end: usize, root: Option<usize>) -> Result<Vec<usize>, Error> {
        let up = std::iter::successors(Some(end), |&i| self.parents[i]);
        let mut joints: Vec<usize> = up
            .filter(|&i| i == end || Some(i) == root || !self.twist[i])
            .collect();
        let count = match root {
            None => 3,
            Some(root) => joints.iter().position(|&j| j == root).map_or(0, |n| n + 1),
        };
        if count < 3 || joints.len() < count {
            let name = &self.bones[end].name;
            let why = match root.map(|r| &self.bones[r].name) {
                None => format!(
                    "{name:?} has no two bones above it that could bend. Move it with \"keys\" \
                     or \"follow\""
                ),
                Some(r) => format!("{r:?} is not two or more bones above {name:?}"),
            };
            return Err(Error::spec(at, why));
        }
        joints.truncate(count);
        joints.reverse();
        Ok(joints)
    }
}

/// The axis the joints bend around most in the base and at rest, seen from
/// the first of them. Zero for a limb that is always straight.
fn hinge(ir: &ModelIr, base: &Base<'_>, seconds: f64, joints: &[usize]) -> DVec3 {
    let bent = |local: Vec<Rigid>| {
        let world = on_parents(&ir.bones, &local);
        let at = |n: usize| world[joints[n]].pos;
        let first = at(1) - at(0);
        let normal = first.cross(at(joints.len() - 1) - at(1));
        world[joints[0]].rot.conjugate() * normal
    };
    let times = (0..16).map(|n| base.at(seconds * f64::from(n) / 15.0, seconds));
    let rest = ir.bones.iter().map(|b| prybar_mdl::ir::Pose {
        position: b.position,
        quat: b.quat,
    });
    let rest = bent(rest.map(Rigid::from).collect());
    let all: DVec3 = times.map(bent).sum();
    let axis = all.normalize_or_zero();
    if axis == DVec3::ZERO {
        rest.normalize_or_zero()
    } else {
        axis
    }
}
