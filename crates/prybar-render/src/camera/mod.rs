mod extent;
mod eye;
mod fit;
mod project;

pub use extent::extent;
pub use fit::fit;

use glam::{Mat4, Vec3};

use crate::view::Angle;

/// One view: the projection and the directions shading needs.
#[derive(Debug, Clone, Copy)]
pub struct Camera {
    pub view_proj: Mat4,
    /// Unit vector toward the key light.
    pub light: Vec3,
    /// Unit vector from the model toward the camera.
    pub toward_eye: Vec3,
    pub right: Vec3,
    pub up: Vec3,
    /// No perspective: every depth is at the same scale.
    pub exact: bool,
    /// The point in the middle of the picture.
    pub center: Vec3,
    /// Units across the picture at `center`.
    pub span: f32,
    /// Share of the height that a wide screen shows; 1 is all of it.
    pub seen: f32,
}

/// What a camera is asked to show.
#[derive(Debug, Clone, Copy)]
pub struct Shot {
    pub angle: Angle,
    /// Degrees; an exact angle has its own.
    pub yaw: f32,
    pub pitch: f32,
    pub focus: Option<Vec3>,
    /// What to center on without a focus; the middle of the box when
    /// `None`.
    pub middle: Option<Vec3>,
    pub span: Option<f32>,
    /// Start this many units in front of the center.
    pub slice: Option<f32>,
}

impl Shot {
    /// Unit vectors (toward the eye, right, up).
    pub fn axes(&self) -> [Vec3; 3] {
        match (self.angle, self.angle.exact()) {
            (_, Some(row)) => row.3,
            (Angle::Eye(_), _) => [Vec3::Y, Vec3::NEG_X, Vec3::Z],
            _ => turned(self.yaw, self.pitch),
        }
    }
}

/// The axes of a camera at `yaw` and `pitch` degrees. Yaw 0 sits on -Y,
/// where HL2 characters face; the viewport's orbit uses the same turn,
/// a quarter circle back.
fn turned(yaw: f32, pitch: f32) -> [Vec3; 3] {
    let (sy, cy) = yaw.to_radians().sin_cos();
    let (sp, cp) = pitch.clamp(-89.0, 89.0).to_radians().sin_cos();
    let back = Vec3::new(sy * cp, -cy * cp, sp);
    let right = Vec3::Z.cross(back).normalize();
    [back, right, back.cross(right)]
}
