use glam::DVec3;
use prybar_mdl::ir::{Hitbox, ModelIr};

use crate::bones::mesh::place;

/// What a new bone moves.
pub struct Extent {
    pub at: DVec3,
    pub vertices: usize,
    /// In the model; upside down when there are none.
    pub min: DVec3,
    pub max: DVec3,
}

/// The bones from `first` on. A vertex counts for the one that moves it
/// most.
pub fn of(ir: &ModelIr, first: usize) -> Vec<Extent> {
    let none = |b: &prybar_mdl::ir::Bone| Extent {
        at: -DVec3::from_array([0, 1, 2].map(|i| f64::from(b.pose_to_bone[i][3]))),
        vertices: 0,
        min: DVec3::INFINITY,
        max: DVec3::NEG_INFINITY,
    };
    let mut out: Vec<Extent> = ir.bones[first..].iter().map(none).collect();
    let models = ir.body_parts.iter().flat_map(|p| &p.models);
    for v in models.flat_map(|m| &m.vertices) {
        let most = v.weights.iter().max_by(|a, b| a.1.total_cmp(&b.1));
        let own = most.and_then(|w| usize::from(w.0).checked_sub(first));
        if let Some(e) = own.and_then(|i| out.get_mut(i)) {
            let p = place(v);
            (e.vertices, e.min, e.max) = (e.vertices + 1, e.min.min(p), e.max.max(p));
        }
    }
    out
}

/// A box for each, where the model says its boxes itself: a shot at an open
/// door has to hit something.
pub fn hitboxes(ir: &mut ModelIr, first: usize, extents: &[Extent]) {
    let parents: Vec<_> = ir.bones.iter().map(|b| b.parent).collect();
    for set in ir.hitbox_sets.iter_mut().filter(|s| !s.hitboxes.is_empty()) {
        // Of the same group as what it was a part of: a jaw is still head.
        let group = |bone: usize| {
            let up = |&b: &i32| parents.get(usize::try_from(b).ok()?).copied();
            let mut all = std::iter::successors(Some(bone as i32), up).take(parents.len());
            let own = |b| set.hitboxes.iter().find(|h| h.bone == b).map(|h| h.group);
            all.find_map(own).unwrap_or(0)
        };
        let some = extents.iter().enumerate().filter(|e| e.1.vertices > 0);
        let boxes = some.map(|(i, e)| Hitbox {
            bone: (first + i) as i32,
            group: group(first + i),
            min: (e.min - e.at).as_vec3().to_array(),
            max: (e.max - e.at).as_vec3().to_array(),
            ..Hitbox::default()
        });
        let boxes: Vec<_> = boxes.collect();
        set.hitboxes.extend(boxes);
    }
}
