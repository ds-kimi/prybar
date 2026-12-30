use glam::{Mat4, Vec3};
use prybar_mdl::ir::{Bone, ModelIr};

use super::{build, skeleton, tidy, Kind, Mark, Marker};

/// The caller's point. With a bone it is also given relative to that
/// bone, as an attachment there would be.
pub fn mark(ir: &ModelIr, world: &[Mat4], m: &Mark) -> Result<Marker, String> {
    let mut out = build::at(Kind::Mark, &m.name, m.position.into());
    let to_model = turned(ir, world, m);
    if m.aim.is_some() || m.bone.is_some() {
        let axes = [to_model.x_axis, to_model.y_axis, to_model.z_axis];
        out.axes = Some(axes.map(|a| tidy(a.truncate())));
    }
    if let Some(name) = &m.bone {
        let i = bone(ir, name)?;
        let local = world.get(i).map_or(to_model, |w| w.inverse() * to_model);
        skeleton::hang(&mut out, &ir.bones[i].name, local);
    }
    Ok(out)
}

/// At the point, facing where it is aimed; else turned as the attachment
/// of the same name is now, or like the model when there is none.
fn turned(ir: &ModelIr, world: &[Mat4], m: &Mark) -> Mat4 {
    let same = |a: &&prybar_mdl::ir::Attachment| a.name.eq_ignore_ascii_case(&m.name);
    let old = ir.attachments.iter().find(same);
    // Seen from where it points, an object's left is on the right.
    let aimed = m.aim.and_then(|a| a.exact()).map(|r| {
        let [x, y, z] = r.3.map(|v| v.extend(0.0));
        Mat4::from_cols(x, y, z, glam::Vec4::W)
    });
    let old = || old.map(|a| skeleton::placed(world, a));
    let mut turn = aimed.or_else(old).unwrap_or(Mat4::IDENTITY);
    turn.w_axis = Vec3::from(m.position).extend(1.0);
    turn
}

fn bone(ir: &ModelIr, name: &str) -> Result<usize, String> {
    let is = |b: &Bone| b.name.eq_ignore_ascii_case(name);
    ir.bones.iter().position(is).ok_or_else(|| {
        let some: Vec<_> = ir.bones.iter().take(12).map(|b| b.name.as_str()).collect();
        let n = ir.bones.len();
        format!(
            "bone `{name}` not found; the model has {n}: {}",
            some.join(", ")
        )
    })
}
