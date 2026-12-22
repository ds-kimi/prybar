use glam::{DMat3, DMat4, DQuat, DVec3, Vec3};
use prybar_gltf::convention::Record;
use prybar_gltf::Units;

use crate::read::Node;

/// Which axis points up in the file.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Up {
    /// What glTF says and exporters write.
    #[default]
    Y,
    /// For files from tools that skip the conversion.
    Z,
}

/// The file's world space to Source's: Z up, inches.
pub fn to_source(units: Units, scale: f64, up: Up) -> DMat4 {
    let turn = match up {
        Up::Y => DQuat::from_rotation_x(std::f64::consts::FRAC_PI_2),
        Up::Z => DQuat::IDENTITY,
    };
    let size = DVec3::splat(scale / units.scale());
    DMat4::from_scale_rotation_translation(size, turn, DVec3::ZERO)
}

/// Moves the points of a record along when the user overrides how the
/// file is measured.
pub fn follow(record: &mut Record, to: &DMat4) {
    let moved = *to * to_source(record.units, 1.0, Up::Y).inverse();
    let points = [&mut record.illum_position, &mut record.eye_position];
    for p in points.into_iter().flatten() {
        let to = moved.transform_point3(Vec3::from_array(*p).as_dvec3());
        *p = to.as_vec3().to_array();
    }
}

/// The rotation and position nearest to `m`: scale is dropped, and axes
/// that are not quite square (Blender rebuilds bones from head, tail and
/// roll) are squared. `None` when `m` is flat or not finite.
pub fn rigid(m: &DMat4) -> Option<(DQuat, DVec3)> {
    let x = m.x_axis.truncate().try_normalize()?;
    let y = m.y_axis.truncate();
    let y = (y - x * x.dot(y)).try_normalize()?;
    let quat = DQuat::from_mat3(&DMat3::from_cols(x, y, x.cross(y))).normalize();
    let at = m.w_axis.truncate();
    (quat.is_finite() && at.is_finite()).then_some((quat, at))
}

/// Node to parent.
pub fn local(node: &Node) -> DMat4 {
    if let Some(m) = &node.matrix {
        return DMat4::from_cols_array(m);
    }
    let turn = node.rotation.map_or(DQuat::IDENTITY, DQuat::from_array);
    let turn = match turn.length() {
        len if len.is_finite() && len > 1e-9 => turn / len,
        _ => DQuat::IDENTITY,
    };
    let scale = node.scale.map_or(DVec3::ONE, DVec3::from_array);
    let at = node.translation.map_or(DVec3::ZERO, DVec3::from_array);
    DMat4::from_scale_rotation_translation(scale, turn, at)
}
