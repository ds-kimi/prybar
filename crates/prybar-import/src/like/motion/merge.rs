use std::collections::{HashMap, HashSet};

use prybar_gltf::convention::RecordedSequence;
use prybar_mdl::ir::{Animation, IkRule, ModelIr, Sequence};
use prybar_scene::pose;

use super::told::{tell, Told};
use super::{
    remap,
    room::{lower, room},
    same::same,
    unused,
};
use crate::anim::{self, Clip};
use crate::like::{rig::Chains, Bones};
use crate::limits::{self, MAX_SEQUENCES};
use crate::report::ImportReport;
use crate::Error;

type Clips<'a> = HashMap<String, &'a Clip>;

/// The other model's sequences, in its order: as they are when the file
/// lacks them or holds them unchanged, else with the file's frames. New
/// ones follow.
pub fn merge(
    ir: &mut ModelIr,
    clips: &[Clip],
    like: &ModelIr,
    (bones, chains): (&Bones, &Chains),
    report: &mut ImportReport,
) -> Result<(), Error> {
    room(like.animations.len(), clips.len())?;
    let mut file = Clips::new();
    let theirs_too: HashSet<String> = like.sequences.iter().map(|s| lower(&s.name)).collect();
    let new = clips
        .iter()
        .filter(|c| !theirs_too.contains(&lower(&c.name)));
    let new: Vec<&Clip> = new.collect();
    file.extend(clips.iter().map(|c| (lower(&c.name), c)));
    let count = ("sequences", like.sequences.len() + new.len(), MAX_SEQUENCES);
    limits::check(report, count, "Remove unused actions in Blender.")?;
    theirs(ir, file, like, (bones, chains), report);
    unused::drop(ir, &like.sequences);
    for clip in new {
        let at = ir.animations.len() as i16;
        ir.animations.push(Animation {
            ik_rules: chains.released(),
            ..anim::animation(clip, &ir.bones)
        });
        ir.sequences
            .push(anim::sequence(&clip.name, clip.known.as_ref(), at));
    }
    Ok(())
}

/// Every sequence of `like`, over which `file` goes.
fn theirs(
    ir: &mut ModelIr,
    mut file: Clips<'_>,
    like: &ModelIr,
    (bones, chains): (&Bones, &Chains),
    report: &mut ImportReport,
) {
    let remap = |i| remap::animation(like, i, &ir.bones, (bones, chains));
    ir.animations = (0..like.animations.len()).map(remap).collect();
    let rest = anim::bind(&ir.bones);
    let mut told = Told::default();
    for (i, theirs) in like.sequences.iter().enumerate() {
        let mut seq = remap::sequence(theirs, &ir.bones, bones, chains);
        match file.remove(&lower(&theirs.name)) {
            None => told.kept.push(theirs.name.clone()),
            Some(clip) if same(clip, (like, i), (&bones.like, &rest)) => {}
            Some(clip) => {
                let rules = chains.rules(pose::animation(like, i), bones);
                replace(ir, (&mut seq, rules), clip, (like, i), &mut told);
            }
        }
        let still = pose::animation(like, i).is_none_or(|a| a.frames.is_empty());
        if still && seq.anims == theirs.anims {
            told.empty.push(theirs.name.clone());
        }
        ir.sequences.push(seq);
    }
    tell(&told, report);
}

/// Gives `seq`, number `i` of `like`, the frames of `clip`, under the IK
/// rules it had.
fn replace(
    ir: &mut ModelIr,
    (seq, ik_rules): (&mut Sequence, Vec<IkRule>),
    clip: &Clip,
    (like, i): (&ModelIr, usize),
    told: &mut Told,
) {
    let theirs = pose::animation(like, i);
    let known = RecordedSequence {
        flags: seq.flags,
        anim_flags: theirs.map_or(0, |a| a.flags),
        ..RecordedSequence::default()
    };
    let clip = Clip {
        name: clip.name.clone(),
        fps: clip.fps,
        frames: clip.frames.clone(),
        known: Some(known),
    };
    if seq.anims.len() > 1 || theirs.is_some_and(|a| !a.movements.is_empty()) {
        told.lost.push(seq.name.clone());
    }
    told.changed.push(seq.name.clone());
    seq.anims = vec![ir.animations.len() as i16];
    (seq.group_size, seq.param_index) = ([1, 1], [-1, -1]);
    ir.animations.push(Animation {
        ik_rules,
        ..anim::animation(&clip, &ir.bones)
    });
}
