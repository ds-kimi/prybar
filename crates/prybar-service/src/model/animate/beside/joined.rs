use super::mesh::meshes;
use prybar_mdl::ir::{Bone, Pose};
use prybar_mdl::ModelIr;
use prybar_scene::pose;

/// What a vertex can name.
const MOST: usize = 256;

/// Puts `other`, doing its sequence `does`, into `ir`, so that its bones move
/// along in the frames of sequence `seq`. Only for a picture.
pub fn joined(
    ir: &mut ModelIr,
    seq: usize,
    (other, does): (&ModelIr, Option<usize>),
) -> Result<(), String> {
    let first = ir.bones.len();
    let both = first + other.bones.len();
    if both > MOST {
        return Err(format!(
            "The two models have {both} bones, and at most {MOST} fit one picture"
        ));
    }
    let on = |b: &Bone| {
        let same = |a: &Bone| a.name.eq_ignore_ascii_case(&b.name);
        ir.bones.iter().position(same).filter(|_| does.is_none())
    };
    let on: Vec<Option<usize>> = other.bones.iter().map(on).collect();
    let bones = other.bones.iter().zip(&on);
    let bones: Vec<Bone> = bones.map(|(b, on)| bone(b, *on, first)).collect();
    ir.bones.extend(bones);
    ir.attachments.extend(other.attachments.iter().map(|a| {
        let mut a = a.clone();
        (a.name, a.bone) = (named(&a.name), a.bone.saturating_add(first as i32));
        a
    }));
    meshes(ir, other, first);
    frames(ir, seq, (other, does), first);
    Ok(())
}

fn named(name: &str) -> String {
    format!("other:{name}")
}

/// One that goes with a bone of the first model sits exactly on it.
fn bone(b: &Bone, on: Option<usize>, first: usize) -> Bone {
    let mut b = b.clone();
    b.name = named(&b.name);
    if b.parent >= 0 {
        b.parent = b.parent.saturating_add(first as i32);
    }
    if let Some(on) = on {
        b.parent = on as i32;
        (b.position, b.quat, b.rotation) = ([0.0; 3], [0.0, 0.0, 0.0, 1.0], [0.0; 3]);
    }
    b
}

/// The other bones in every frame of the animation of `seq`.
fn frames(ir: &mut ModelIr, seq: usize, (other, does): (&ModelIr, Option<usize>), first: usize) {
    let anim = ir.sequences.get(seq).and_then(|s| s.anims.first());
    let anim = anim.and_then(|a| ir.animations.get_mut(usize::try_from(*a).ok()?));
    let Some(anim) = anim else { return };
    let ratio = does
        .and_then(|s| pose::animation(other, s))
        .map_or(1.0, |a| pose::rate(a) / pose::rate(anim));
    // Where the first ones are does not matter to how the others are stored.
    let rest = |b: &Bone| Pose {
        position: b.position,
        quat: b.quat,
    };
    let bind: Vec<Pose> = ir.bones.iter().map(rest).collect();
    for (f, frame) in anim.frames.iter_mut().enumerate() {
        let mut all = bind.clone();
        if let Some(now) = does.and_then(|s| pose::sample(other, s, f as f32 * ratio)) {
            all.truncate(first);
            all.extend(now);
        }
        frame.truncate(first);
        frame.extend(pose::store(&ir.bones, &all, None).into_iter().skip(first));
    }
}
