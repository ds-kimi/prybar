use glam::DMat4;

use crate::read::Gltf;
use crate::space::local;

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

    /// The nearest ancestor of each node that `wanted` holds, in one pass:
    /// asking node by node would walk a deep chain again each time.
    pub fn nearest(&self, wanted: impl Fn(usize) -> bool) -> Vec<Option<usize>> {
        let mut out: Vec<Option<usize>> = vec![None; self.parent.len()];
        for &i in &self.order {
            let above = self.parent[i];
            out[i] = above.and_then(|p| Some(p).filter(|&p| wanted(p)).or(out[p]));
        }
        out
    }

    /// `node`'s parent, its parent, and so on.
    pub fn ancestors(&self, node: usize) -> impl Iterator<Item = usize> + '_ {
        let up = |i: &usize| self.parent.get(*i).copied().flatten();
        std::iter::successors(up(&node), up)
    }
}
