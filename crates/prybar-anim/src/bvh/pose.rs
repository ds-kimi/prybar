use glam::{DQuat, DVec3};

use super::{Bvh, Channel, Joint};
use crate::math::{axis_angle, Rigid};

impl Bvh {
    /// Every joint in the file's own space, in frame `f`.
    pub(crate) fn pose(&self, f: usize) -> Vec<Rigid> {
        let from = f.min(self.frames() - 1) * self.width;
        let values = &self.values[from..from + self.width];
        let mut out: Vec<Rigid> = Vec::with_capacity(self.joints.len());
        for j in &self.joints {
            let above = j.parent.map_or(Rigid::IDENTITY, |p| out[p]);
            out.push(above.then(own(j, &values[j.first..])));
        }
        out
    }

    /// With each joint turned as `own` says, or as the one above it.
    pub(crate) fn rest(&self, own: impl Fn(usize) -> Option<DQuat>) -> Vec<Rigid> {
        let mut out: Vec<Rigid> = Vec::with_capacity(self.joints.len());
        for (i, j) in self.joints.iter().enumerate() {
            let above = j.parent.map_or(Rigid::IDENTITY, |p| out[p]);
            let pos = above.pos + above.rot * DVec3::from(j.offset);
            let rot = own(i).unwrap_or(above.rot);
            out.push(Rigid { pos, rot });
        }
        out
    }
}

/// A joint on the one above it. A place in the frames is instead of the
/// offset, not on top of it: that is how all known writers mean it.
fn own(j: &Joint, values: &[f32]) -> Rigid {
    let (mut pos, mut rot) = (DVec3::from(j.offset), DQuat::IDENTITY);
    for (c, &v) in j.channels.iter().zip(values) {
        match *c {
            Channel::Move(axis) => pos[axis] = v.into(),
            Channel::Turn(axis) => rot *= axis_angle(DVec3::AXES[axis], v.into()),
        }
    }
    Rigid { pos, rot }
}
