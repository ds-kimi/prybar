use std::collections::HashMap;

use glam::DMat4;

use crate::read::Skin;
use crate::report::ImportReport;

/// Bind poses gathered from every skin, by joint node.
#[derive(Default)]
pub struct Binds {
    /// Joint to Source space.
    pub world: HashMap<usize, DMat4>,
    /// What takes a posed joint back to its bind pose.
    pub unpose: HashMap<usize, DMat4>,
}

impl Binds {
    /// The first skin to name a joint decides, for both.
    pub fn add(&mut self, joint: usize, bind: DMat4, undo: Option<DMat4>) {
        if self.world.contains_key(&joint) {
            return;
        }
        self.world.insert(joint, bind);
        let undo = undo.filter(DMat4::is_finite);
        self.unpose.extend(undo.map(|m| (joint, m)));
    }

    /// Adds a skin without matrices, which glTF reads as identity: its
    /// vertices are stored relative to the joint, and the nodes are the
    /// bind pose. Gives its mesh to Source matrix, `None`
    /// without joints.
    pub fn unbound(
        &mut self,
        skin: &Skin,
        posed: &[DMat4],
        report: &mut ImportReport,
    ) -> Option<DMat4> {
        for (&j, now) in skin.joints.iter().zip(posed) {
            self.add(j, *now, None);
        }
        if posed.len() > 1 {
            report.warn("A skin has no bind pose; its mesh follows the first joint");
        }
        // Not the node: another skin may have set a bind pose for the bone.
        self.world.get(skin.joints.first()?).copied()
    }
}
