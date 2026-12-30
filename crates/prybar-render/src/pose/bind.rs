use glam::Mat4;
use prybar_mdl::ir::{Bone, ModelIr};
use prybar_scene::pose;

/// Bones in bind pose. `pose_to_bone` is what the vertices were bound
/// with; the parent chain stands in when a file holds a broken one.
pub fn bind_world(ir: &ModelIr) -> Vec<Mat4> {
    let chain = pose::compose(&ir.bones, &[]);
    let one = |(b, w): (&Bone, Mat4)| {
        let m = pose::inverse_bind(&b.pose_to_bone);
        let ok = m.is_finite() && (0.5..2.0).contains(&m.determinant().abs());
        if ok {
            m.inverse()
        } else {
            w
        }
    };
    ir.bones.iter().zip(chain).map(one).collect()
}
