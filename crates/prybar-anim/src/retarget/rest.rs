use glam::{DMat3, DQuat, DVec3};

use super::body::Body;
use super::crooked::straight;
use super::seed::along_bones;
use super::size::hips;
use crate::bvh::Bvh;
use crate::math::Rigid;

/// A body standing upright: its joints, and which way it faces.
#[derive(Debug, Clone)]
pub struct Rest {
    pub pose: Vec<Rigid>,
    pub up: DVec3,
    pub left: DVec3,
}

impl Rest {
    /// `None` when `pose` is nobody who stands.
    pub fn new(pose: Vec<Rigid>, body: &Body) -> Option<Self> {
        let [l, r] = [0, 1].map(|i| body.legs[i].joints.map(|j| j.map(|j| pose[j].pos)));
        let (l, r) = l.zip(r)?;
        let hips = hips(&pose, body);
        let up = square(hips - (l[2] + r[2]) / 2.0);
        let left = l[0] - r[0];
        let left = square(left - up * left.dot(up));
        let top = body.head.or(body.spine.last().copied());
        let along = |v: DVec3| v.normalize_or_zero().dot(up);
        let over = top.is_none_or(|t| along(pose[t].pos - hips) > 0.7);
        let under = [l, r].iter().all(|l| along(l[0] - l[2]) > 0.8);
        let fine = over && under && left != DVec3::ZERO;
        fine.then_some(Rest { pose, up, left })
    }

    /// The rest of a file: no joint turned, or, when that is nobody who
    /// stands, a T-pose in which the bones point along their own first axis.
    pub fn of(bvh: &Bvh, body: &Body) -> Option<Self> {
        let turned = |all: Vec<(usize, DQuat)>, rest: Option<DQuat>| {
            let own = |i: usize| all.iter().find(|t| t.0 == i).map(|t| t.1).or(rest);
            Rest::new(bvh.rest(own), body)
        };
        let Some(zero) = Rest::new(bvh.rest(|_| Some(DQuat::IDENTITY)), body) else {
            return turned(along_bones(body), None);
        };
        turned(straight(&zero, body), Some(DQuat::IDENTITY))
    }

    /// From x right, y forward, z up to the axes this one has.
    pub fn axes(&self) -> DQuat {
        let forward = self.left.cross(self.up);
        DQuat::from_mat3(&DMat3::from_cols(-self.left, forward, self.up)).normalize()
    }
}

/// A direction, exactly along an axis when it nearly is.
fn square(v: DVec3) -> DVec3 {
    let v = v.normalize_or_zero();
    let axis = DVec3::AXES.into_iter().find(|a| a.dot(v).abs() > 0.95);
    axis.map_or(v, |a| a * a.dot(v).signum())
}
