use glam::{DMat4, DQuat, DVec3};
use prybar_mdl::ir::Pose;

use super::part::{posed, Tracks};
use crate::read::Doc;
use crate::skeleton::{under, Skeleton};
use crate::space::rigid;
use crate::tree::Tree;

/// The nodes that place the bones, ready to be posed frame by frame.
pub struct Rig<'a> {
    doc: &'a Doc,
    tree: &'a Tree,
    space: DMat4,
    pub skeleton: &'a Skeleton,
    /// The joints and everything above them, parents first.
    nodes: Vec<usize>,
    /// Which nodes those are.
    wanted: Vec<bool>,
    /// The joint of each bone.
    joints: Vec<usize>,
    world: Vec<DMat4>,
}

impl<'a> Rig<'a> {
    pub fn new((doc, tree): (&'a Doc, &'a Tree), space: DMat4, skeleton: &'a Skeleton) -> Self {
        let mut wanted = vec![false; tree.parent.len()];
        for &i in tree.order.iter().rev() {
            wanted[i] |= skeleton.of_node.contains_key(&i);
            if let Some(p) = tree.parent[i].filter(|_| wanted[i]) {
                wanted[p] = true;
            }
        }
        let mut joints: Vec<usize> = skeleton.of_node.keys().copied().collect();
        joints.sort_by_key(|j| skeleton.of_node[j]);
        Rig {
            doc,
            tree,
            space,
            skeleton,
            nodes: tree.order.iter().copied().filter(|&i| wanted[i]).collect(),
            wanted,
            joints,
            world: tree.world.clone(),
        }
    }

    /// Nodes posed for each frame, for counting the work.
    pub fn size(&self) -> usize {
        self.nodes.len()
    }

    /// Whether moving `node` moves a bone.
    pub fn holds(&self, node: usize) -> bool {
        self.wanted[node]
    }

    /// Every bone relative to its parent at `t` seconds, roots in model
    /// space.
    pub fn at(&mut self, tracks: &Tracks<'_>, t: f64) -> Vec<Pose> {
        for &i in &self.nodes {
            let above = self.tree.parent[i].map_or(self.space, |p| self.world[p]);
            self.world[i] = above * posed(self.doc, i, tracks, t);
        }
        let bones = &self.skeleton.bones;
        let mut placed: Vec<(DQuat, DVec3)> = Vec::with_capacity(bones.len());
        let mut out = Vec::with_capacity(bones.len());
        for (bone, &joint) in bones.iter().zip(&self.joints) {
            let own = rigid(&self.world[joint]).unwrap_or((DQuat::IDENTITY, DVec3::ZERO));
            let parent = usize::try_from(bone.parent).ok();
            let (position, quat) = under(parent.and_then(|p| placed.get(p)).copied(), own);
            out.push(Pose { position, quat });
            placed.push(own);
        }
        out
    }
}
