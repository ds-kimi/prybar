use super::{found, Check, Finding};
use crate::rig::Role;
use crate::{Clip, Known};

/// Units below the lowest place in the model's own sequences.
const BELOW: f64 = 1.5;

/// Feet, knees and hands under z 0.
pub fn floor(k: &Known, clip: &Clip, own: Option<usize>) -> Vec<Finding> {
    // Without feet nothing says where the ground is.
    if k.with_role(Role::Foot).is_empty() {
        return Vec::new();
    }
    let one = |i: usize| {
        let seen = k.own((i, None), own);
        let low = seen.iter().map(|r| r.pos.z).fold(0.0, f64::min);
        let z = clip.world.iter().map(|f| f[i].pos.z).enumerate();
        let (f, z) = z.min_by(|a, b| a.1.total_cmp(&b.1))?;
        let hint = "goes below the ground (z 0), lower than in any sequence of the model";
        (z < low - BELOW).then(|| found((k, clip), Check::Floor, (i, f), (-z, "units"), hint))
    };
    let roles = [Role::Foot, Role::Toe, Role::Hand, Role::Calf];
    let bones = roles.into_iter().flat_map(|r| k.with_role(r));
    bones.filter_map(one).collect()
}
