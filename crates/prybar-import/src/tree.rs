use glam::{DMat4, DQuat, DVec3};

use crate::read::{Gltf, Node};

/// The node hierarchy, walked once.
pub struct Tree {
    pub parent: Vec<Option<usize>>,
    /// Node to file world space.
    pub world: Vec<DMat4>,
    /// Every reachable node, parents first, in file order.
    pub order: Vec<usize>,
    /// How many of `order` belong to the shown scene; they come first.
    pub shown: usize,
}

impl Tree {
    pub fn new(gltf: &Gltf) -> Self {
        let count = gltf.nodes.len();
        let mut child = vec![false; count];
        for &c in gltf.nodes.iter().flat_map(|n| &n.children) {
            if let Some(c) = child.get_mut(c) {
                *c = true;
            }
        }
        let loose = || (0..count).filter(|&i| !child[i]);
        let mut tree = Tree {
            parent: vec![None; count],
            world: vec![DMat4::IDENTITY; count],
            order: Vec::with_capacity(count),
            shown: 0,
        };
        let mut seen = vec![false; count];
        match gltf.scenes.get(gltf.scene.unwrap_or(0)) {
            Some(scene) => tree.walk(gltf, scene.nodes.iter().copied(), &mut seen),
            None => tree.walk(gltf, loose(), &mut seen),
        }
        tree.shown = tree.order.len();
        // Joints may sit outside the scene.
        tree.walk(gltf, loose(), &mut seen);
        tree
    }

    /// Depth first from `roots`. A node already `seen` is not entered
    /// again, so a cycle or a shared child cannot loop.
    fn walk(&mut self, gltf: &Gltf, roots: impl Iterator<Item = usize>, seen: &mut [bool]) {
        let mut todo: Vec<(usize, Option<usize>)> = roots.map(|r| (r, None)).collect();
        todo.reverse();
        while let Some((i, parent)) = todo.pop() {
            let Some(node) = gltf.nodes.get(i).filter(|_| !seen[i]) else {
                continue;
            };
            seen[i] = true;
            let above = parent.map_or(DMat4::IDENTITY, |p| self.world[p]);
            (self.parent[i], self.world[i]) = (parent, above * local(node));
            self.order.push(i);
            todo.extend(node.children.iter().rev().map(|&c| (c, Some(i))));
        }
    }

    /// `node`'s parent, its parent, and so on.
    pub fn ancestors(&self, node: usize) -> impl Iterator<Item = usize> + '_ {
        let up = |i: &usize| self.parent.get(*i).copied().flatten();
        std::iter::successors(up(&node), up)
    }
}

fn local(node: &Node) -> DMat4 {
    if let Some(m) = &node.matrix {
        return DMat4::from_cols_array(m);
    }
    let turn = node.rotation.map_or(DQuat::IDENTITY, DQuat::from_array);
    let turn = match turn.length() {
        len if len.is_finite() && len > 1e-9 => turn / len,
        _ => DQuat::IDENTITY,
    };
    let scale = node.scale.map_or(DVec3::ONE, DVec3::from_array);
    let at = node.translation.map_or(DVec3::ZERO, DVec3::from_array);
    DMat4::from_scale_rotation_translation(scale, turn, at)
}
