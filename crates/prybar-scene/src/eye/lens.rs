use glam::Vec3;
use prybar_mdl::ir::{Eyeball, ModelIr};

/// The projection of one eyeball in the bind pose: model space to iris UV.
#[derive(Debug, Clone, Copy)]
pub struct Lens {
    origin: Vec3,
    /// How U and V grow, iris scale included.
    axes: [Vec3; 2],
}

impl Lens {
    /// `center` is the middle of the eye's mesh. `None` when the record
    /// is broken.
    pub fn new(ir: &ModelIr, eye: &Eyeball, center: Vec3) -> Option<Lens> {
        let bone = ir.bones.get(usize::try_from(eye.bone).ok()?)?;
        let m = bone.pose_to_bone.map(|row| Vec3::from_slice(&row));
        let turn = |v: Vec3| m[0] * v.x + m[1] * v.y + m[2] * v.z;
        let shift = Vec3::from_array(bone.pose_to_bone.map(|row| row[3]));
        let origin = turn(Vec3::from_array(eye.origin) - shift);
        let up = turn(Vec3::from_array(eye.up));
        let ahead = turn(Vec3::from_array(eye.forward)).try_normalize()?;
        // The engine aims eyes at what they look at, so models get away
        // with a `forward` out of the back of the head (Kleiner's is).
        let behind = ahead.dot(center - origin) < 0.0;
        let ahead = if behind { -ahead } else { ahead };
        let right = ahead.cross(up).try_normalize()?;
        // `z_offset` is the tangent of the angle an eye is turned out by.
        let ahead = (ahead + right * eye.z_offset).try_normalize()?;
        let right = ahead.cross(up).try_normalize()?;
        let up = right.cross(ahead);
        let axes = [-right * eye.iris_scale, -up * eye.iris_scale];
        let sound = eye.iris_scale > 0.0 && origin.is_finite();
        (sound && axes.iter().all(|a| a.is_finite())).then_some(Lens { origin, axes })
    }

    /// Where the iris texture is over model space point `p`.
    pub fn at(&self, p: Vec3) -> [f32; 2] {
        self.axes.map(|a| 0.5 + a.dot(p - self.origin))
    }
}
