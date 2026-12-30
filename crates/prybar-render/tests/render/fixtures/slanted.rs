use prybar_mdl::ir::ModelIr;

use super::{barrel, MUZZLE};

/// The barrel, its muzzle cut at 45 degrees: the lower side sticks out.
pub fn slanted() -> ModelIr {
    let mut ir = barrel();
    for v in &mut ir.body_parts[0].models[0].vertices {
        if v.position[0] == MUZZLE[0] {
            v.position[0] -= v.position[2] - MUZZLE[2];
        }
    }
    ir
}
