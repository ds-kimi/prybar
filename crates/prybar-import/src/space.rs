use glam::{DMat3, DMat4, DQuat, DVec3};
use prybar_gltf::Units;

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
