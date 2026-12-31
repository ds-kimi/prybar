// limits: allow fns -- the type and what it is read from
use glam::{DQuat, DVec3, Mat3, Quat, Vec3};
use prybar_mdl::ir::{Mat3x4, Pose};

use super::slerp;

/// Past any map; a position out there is broken, and a few of them added
/// up would no longer fit a model file.
const FAR: f32 = 1e7;

/// A place and a direction: takes points of a bone into the space above it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rigid {
    pub pos: DVec3,
    pub rot: DQuat,
}

impl Rigid {
    pub const IDENTITY: Rigid = Rigid {
        pos: DVec3::ZERO,
        rot: DQuat::IDENTITY,
    };

    /// `self` after `inner`, as a parent comes before its child.
    pub fn then(self, inner: Rigid) -> Rigid {
        Rigid {
            pos: self.pos + self.rot * inner.pos,
            rot: (self.rot * inner.rot).normalize(),
        }
    }

    /// Where `other` is, seen from `self`.
    pub fn sees(self, other: Rigid) -> Rigid {
        let back = self.rot.conjugate();
        Rigid {
            pos: back * (other.pos - self.pos),
            rot: (back * other.rot).normalize(),
        }
    }

    /// `k` of the way to `other`.
    pub fn toward(self, other: Rigid, k: f64) -> Rigid {
        Rigid {
            pos: self.pos.lerp(other.pos, k),
            rot: slerp(self.rot, other.rot, k),
        }
    }
}

/// A broken pose reads as `prybar_scene` shows it: no move, no turn.
impl From<Pose> for Rigid {
    fn from(p: Pose) -> Self {
        let (pos, rot) = (Vec3::from_array(p.position), Quat::from_array(p.quat));
        let len = rot.length_squared();
        let fine = rot.is_finite() && len.is_finite() && len > 1e-8;
        Rigid {
            pos: if pos.is_finite() && pos.abs().max_element() < FAR {
                pos.as_dvec3()
            } else {
                DVec3::ZERO
            },
            rot: if fine {
                rot.as_dquat().normalize()
            } else {
                DQuat::IDENTITY
            },
        }
    }
}

/// An attachment on its bone.
impl From<Mat3x4> for Rigid {
    fn from(m: Mat3x4) -> Self {
        let column = |c: usize| Vec3::new(m[0][c], m[1][c], m[2][c]);
        let turn = Mat3::from_cols(column(0), column(1), column(2));
        Rigid::from(Pose {
            position: column(3).to_array(),
            quat: Quat::from_mat3(&turn).to_array(),
        })
    }
}
