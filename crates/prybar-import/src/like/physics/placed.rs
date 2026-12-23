use glam::Vec3;
use prybar_export::smd::placed_solids;
use prybar_mdl::ir::{ModelIr, Physics};
use prybar_scene::pose::inverse_bind;

/// `theirs`, the collision of `like`, as Source stores it: VTMB alone
/// gives solids a pose of their own, which the import has no place for.
pub fn plain(theirs: &Physics, like: &ModelIr) -> Physics {
    let mut out = theirs.clone();
    if like.version != 2531 {
        return out;
    }
    let ragdoll = out.solids.len() > 1;
    for (solid, placed) in out.solids.iter_mut().zip(placed_solids(like)) {
        let bone = like.bones.get(placed.bone).filter(|_| ragdoll);
        let bind = bone.map(|b| inverse_bind(&b.pose_to_bone));
        let store = |p: [f32; 3]| match &bind {
            Some(m) => m.transform_point3(Vec3::from_array(p)).to_array(),
            None => p,
        };
        for (piece, triangles) in solid.pieces.iter_mut().zip(placed.pieces) {
            piece.triangles = triangles.into_iter().map(|t| t.map(store)).collect();
        }
    }
    out
}
