use glam::{Mat4, Vec3};

use super::{trail, Take};
use crate::marker::Mark;

/// The caller's marks. One on a bone is where it was asked for at the first
/// moment shown, and goes where the bone goes.
pub struct Held {
    marks: Vec<Mark>,
    /// Bone and place on it, for each mark.
    on: Vec<Option<(usize, Vec3)>>,
}

impl Held {
    pub fn new(marks: &[Mark], take: &Take, frame: f32) -> Self {
        let world = trail::world(take, frame);
        let on = |m: &Mark| {
            let name = m.bone.as_ref()?;
            let bones = &take.ir.bones;
            let i = bones
                .iter()
                .position(|b| b.name.eq_ignore_ascii_case(name))?;
            let to_bone = world.get(i)?.inverse();
            Some((i, to_bone.transform_point3(m.position.into())))
        };
        Self {
            on: marks.iter().map(on).collect(),
            marks: marks.to_vec(),
        }
    }

    /// The marks with the bones at `world`.
    pub fn at(&self, world: &[Mat4]) -> Vec<Mark> {
        let mut marks = self.marks.clone();
        for (m, on) in marks.iter_mut().zip(&self.on) {
            if let Some((w, p)) = on.and_then(|(i, p)| Some((world.get(i)?, p))) {
                m.position = w.transform_point3(p).to_array();
            }
        }
        marks
    }
}
