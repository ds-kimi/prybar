use prybar_gltf::convention::{RecordedAttachment, ATTACHMENT_BONE};
use prybar_mdl::ir::Bone;

use crate::read::Node;

/// The bone a node says it follows: its `bone` property, else what the
/// export recorded. `None` when neither names a bone of the model.
pub fn named(node: &Node, known: Option<&RecordedAttachment>, bones: &[Bone]) -> Option<usize> {
    let find = |name: &str| {
        let same = |b: &Bone| b.name.eq_ignore_ascii_case(name);
        bones.iter().position(same)
    };
    let own = node.extras[ATTACHMENT_BONE].as_str();
    let known = known.map(|k| k.bone.as_str());
    own.and_then(find).or_else(|| known.and_then(find))
}
