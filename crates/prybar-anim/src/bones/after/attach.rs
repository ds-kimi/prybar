use glam::{DMat3, DVec3};
use prybar_mdl::ir::ModelIr;

use super::to_bone;
use crate::bones::NewBone;
use crate::math::Rigid;
use crate::spec::hint;
use crate::Error;

/// Hangs what `b` names on the nearest of its bones, which are the last
/// ones and at `joints`.
pub fn attachments(
    ir: &mut ModelIr,
    (at, b): (&str, &NewBone),
    joints: &[DVec3],
) -> Result<(), Error> {
    let first = ir.bones.len() - joints.len();
    for (n, name) in b.attachments.iter().enumerate() {
        let mut all = ir.attachments.iter();
        let found = all.position(|a| a.name.eq_ignore_ascii_case(name));
        let known = ir.attachments.iter().map(|a| a.name.as_str());
        let why = || format!("the model has no attachment {name:?}.{}", hint(name, known));
        let i = found.ok_or_else(|| Error::spec(format!("{at}.attachments[{n}]"), why()))?;
        hang(ir, i, first, joints);
    }
    Ok(())
}

fn hang(ir: &mut ModelIr, i: usize, first: usize, joints: &[DVec3]) {
    let old = usize::try_from(ir.attachments[i].bone).ok();
    let old = old.filter(|&o| o < ir.bones.len()).unwrap_or(0);
    let place = to_bone(ir, old).sees(Rigid::from(ir.attachments[i].local));
    let far = |j: usize| joints[j].distance_squared(place.pos);
    let near = (0..joints.len()).min_by(|&a, &b| far(a).total_cmp(&far(b)));
    let near = near.unwrap_or(0);
    let turn = DMat3::from_quat(place.rot);
    let pos = place.pos - joints[near];
    let row = |r: usize| [turn.row(r).x, turn.row(r).y, turn.row(r).z, pos[r]].map(|c| c as f32);
    ir.attachments[i].bone = (first + near) as i32;
    ir.attachments[i].local = [row(0), row(1), row(2)];
}
