//! studiomdl turns some of what it reads a quarter about Z, `(x, y)` to
//! `(-y, x)`, on its way into the MDL (measured with GMod's studiomdl):
//! `$illumposition` and `$eyeposition` of every model, and the meshes,
//! collision and attachments of a `$staticprop`. Boxes and hitboxes stay.
//! Here is the way back, so a rebuilt model faces where the original did.

use prybar_mdl::ir::{Mat3x4, Vec3};
use prybar_mdl::ModelIr;

const STATIC_PROP: i32 = 0x10;

/// Whether the QC says `$staticprop`. The bit has another meaning in
/// GoldSrc files (versions up to 14).
pub(crate) fn static_prop(ir: &ModelIr) -> bool {
    ir.version > 14 && ir.flags & STATIC_PROP != 0
}

/// What studiomdl must read for `v` to end up in the MDL. Subtracted from
/// zero, as a negated 0 prints as `-0.000000`.
pub(crate) fn back([x, y, z]: Vec3) -> Vec3 {
    [y, 0.0 - x, z]
}

/// [`back`] for the meshes of a static prop, nothing for any other.
pub(crate) fn of_mesh(ir: &ModelIr) -> fn(Vec3) -> Vec3 {
    match static_prop(ir) {
        true => back,
        false => |v| v,
    }
}

/// [`of_mesh`] for a transform in the space of a bone.
pub(crate) fn of_local(ir: &ModelIr, m: &Mat3x4) -> Mat3x4 {
    match static_prop(ir) {
        true => [m[1], m[0].map(|c| 0.0 - c), m[2]],
        false => *m,
    }
}
