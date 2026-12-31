use glam::{DQuat, DVec3, Mat3, Vec3};
use prybar_mdl::ir::ModelIr;

use crate::math::Rigid;
use crate::rig::bones::place as stand;

/// A bone at `at`, turned like the model.
pub fn unturned(at: DVec3) -> Rigid {
    Rigid {
        pos: at,
        rot: DQuat::IDENTITY,
    }
}

/// What takes the mesh to bone `i`, as the file has it; from the bind pose
/// when that is no turn and move.
pub fn to_bone(ir: &ModelIr, i: usize) -> Rigid {
    let m = ir.bones[i].pose_to_bone;
    let column = |c: usize| Vec3::new(m[0][c], m[1][c], m[2][c]);
    let turn = Mat3::from_cols(column(0), column(1), column(2));
    let off = (turn.transpose() * turn - Mat3::IDENTITY).to_cols_array();
    match off.iter().all(|c| c.abs() < 1e-3) && turn.determinant() > 0.0 {
        true => Rigid::from(m),
        false => stand(ir, &[])[i].sees(Rigid::IDENTITY),
    }
}
