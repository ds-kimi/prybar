mod tree;

use glam::{DQuat, DVec3, EulerRot};

/// A skeleton in a file: names, parents, offsets.
pub struct Skeleton {
    pub joints: Vec<(String, Option<usize>, DVec3)>,
    /// How each joint is turned in the pose the motion counts from.
    pub rest: Vec<DQuat>,
    /// `ZXY` and the like.
    pub order: &'static str,
}

/// Where the root is and how the joints are turned away from the rest, by
/// their names, in the space of the file.
pub type Frame = (DVec3, Vec<(&'static str, DQuat)>);

impl Skeleton {
    pub fn new(joints: &[(&str, i32, [f64; 3])], order: &'static str) -> Self {
        let one = |j: &(&str, i32, [f64; 3])| (j.0.into(), usize::try_from(j.1).ok(), j.2.into());
        Skeleton {
            joints: joints.iter().map(one).collect(),
            rest: vec![DQuat::IDENTITY; joints.len()],
            order,
        }
    }

    /// The file. Joints without a turn of their own go with the one above.
    pub fn write(&self, fps: f64, frames: &[Frame]) -> String {
        let mut out = String::from("HIERARCHY\n");
        self.joint(0, &mut out);
        out += &format!(
            "MOTION\nFrames: {}\nFrame Time: {}\n",
            frames.len(),
            1.0 / fps
        );
        for (at, turns) in frames {
            let mut away: Vec<DQuat> = Vec::new();
            for (name, parent, _) in &self.joints {
                let own = turns.iter().find(|t| t.0 == name).map(|t| t.1);
                away.push(own.unwrap_or_else(|| parent.map_or(DQuat::IDENTITY, |p| away[p])));
            }
            out += &format!("{} {} {}", at.x, at.y, at.z);
            for i in self.nested(0) {
                let whole = |i: usize| away[i] * self.rest[i];
                let above = self.joints[i].1.map_or(DQuat::IDENTITY, whole);
                for a in self.angles(above.inverse() * whole(i)) {
                    out += &format!(" {}", a.to_degrees());
                }
            }
            out.push('\n');
        }
        out
    }

    fn angles(&self, q: DQuat) -> [f64; 3] {
        let order = match self.order {
            "ZXY" => EulerRot::ZXY,
            "ZYX" => EulerRot::ZYX,
            "XYZ" => EulerRot::XYZ,
            _ => EulerRot::YXZ,
        };
        q.to_euler(order).into()
    }
}
