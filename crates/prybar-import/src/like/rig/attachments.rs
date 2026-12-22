use std::collections::HashMap;

use glam::Mat4;
use prybar_mdl::ir::{Attachment, Bone, ModelIr};
use prybar_scene::pose::inverse_bind;

use crate::attach::Found;
use crate::like::Bones;

/// The other model's attachments, in its order as the engine knows them
/// by number, placed where the file has them; then the file's new ones.
pub fn attachments(found: &mut Vec<Found>, own: &[Bone], like: &ModelIr, bones: &Bones) {
    let lower = |a: &Attachment| a.name.to_ascii_lowercase();
    let mut file: HashMap<String, Found> = HashMap::new();
    let mut new = Vec::new();
    let known: Vec<String> = like.attachments.iter().map(lower).collect();
    for item in found.drain(..) {
        let name = lower(&item.item);
        match known.contains(&name) && !file.contains_key(&name) {
            true => drop(file.insert(name, item)),
            false => new.push(item),
        }
    }
    for (theirs, name) in like.attachments.iter().zip(&known) {
        found.extend(one(file.remove(name), theirs, bones.own(theirs.bone), own));
    }
    found.extend(new);
}

/// `mine` with what the file does not say, or `theirs` on `bone` when the
/// file lacks it. `None` when that bone is gone.
fn one(mine: Option<Found>, theirs: &Attachment, bone: Option<i32>, own: &[Bone]) -> Option<Found> {
    let Some(mut mine) = mine else {
        let item = Attachment {
            bone: bone?,
            ..theirs.clone()
        };
        return Some(Found { item, lost: false });
    };
    mine.item.flags = theirs.flags;
    Some(match bone.filter(|_| mine.lost) {
        Some(bone) => Found {
            item: rehung(mine.item, bone, own),
            lost: false,
        },
        None => mine,
    })
}

/// `a` where it is, following `bone` instead.
fn rehung(a: Attachment, bone: i32, own: &[Bone]) -> Attachment {
    let to_bone = |b: i32| {
        let bone = usize::try_from(b).ok().and_then(|b| own.get(b));
        bone.map_or(Mat4::IDENTITY, |b| inverse_bind(&b.pose_to_bone))
    };
    let world = to_bone(a.bone).inverse() * inverse_bind(&a.local);
    let local = to_bone(bone) * world;
    let row = |r: usize| local.row(r).to_array();
    Attachment {
        bone,
        local: [row(0), row(1), row(2)],
        ..a
    }
}
