use glam::{Mat4, Vec3};

use super::{Camera, Shot};

/// Where a picture of a view model starts and ends, in units. The game
/// starts at 1 too.
const NEAR: f32 = 1.0;
const FAR: f32 = 4096.0;
/// Units ahead of the eye at which the report tells the width.
const AHEAD: f32 = 10.0;
/// Height of a wide screen for its width.
pub const WIDE: f32 = 9.0 / 16.0;

/// The player's own eye on a view model: at 0,0,0, looking along -Y. `fov`
/// is `ViewModelFOV`, which the engine means for a screen of 4:3 and widens
/// for others; the picture is as wide as a 16:9 one.
pub fn eye(shot: &Shot, fov: u8) -> Camera {
    let [back, right, up] = shot.axes();
    let slope = (f32::from(fov).to_radians() * 0.5).tan() * (4.0 / 3.0);
    let lens = Mat4::perspective_rh(slope.atan() * 2.0, 1.0, NEAR, FAR);
    Camera {
        view_proj: lens * Mat4::look_at_rh(Vec3::ZERO, -back, up),
        light: (right * -0.45 + up * 0.6 + back * 0.65).normalize(),
        toward_eye: back,
        right,
        up,
        exact: false,
        center: -back * AHEAD,
        span: 2.0 * slope * AHEAD,
        seen: WIDE,
    }
}
