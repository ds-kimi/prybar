use prybar_mdl::ir::{Bone, ModelIr};
use prybar_scene::pose::parent;

use crate::rig::{bones, Role};
use crate::Error;

/// The bones of a model, as a limb sees them.
pub struct Tree<'a> {
    pub bones: &'a [Bone],
    pub parents: Vec<Option<usize>>,
    /// Only shares the turn of another.
    pub twist: Vec<bool>,
}

impl<'a> Tree<'a> {
    pub fn new(ir: &'a ModelIr) -> Self {
        let parents = ir.bones.iter().enumerate().map(|(i, b)| parent(b, i));
        let parents: Vec<Option<usize>> = parents.collect();
        let info = bones::all(ir, &parents, None);
        Tree {
            bones: &ir.bones,
            twist: info.iter().map(|b| b.role == Some(Role::Twist)).collect(),
            parents,
        }
    }

    /// From the first that bends to `end`.
    pub fn joints(&self, at: &str, end: usize, root: Option<usize>) -> Result<Vec<usize>, Error> {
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
