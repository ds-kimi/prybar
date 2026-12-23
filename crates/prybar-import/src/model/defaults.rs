use prybar_gltf::convention::Record;
use prybar_mdl::ir::{Animation, ModelIr, Pose};

use super::header::STATIC_PROP;

use crate::anim::{self, Clip};
use crate::limits::{self, MAX_SEQUENCES};
use crate::physics::{self, DEFAULT_MASS};
use crate::report::ImportReport;
use crate::Error;

const RAGDOLL: &str = "The collision mesh follows several bones, as a ragdoll's does, and became \
     one solid that does not bend: give the original model to --like to keep its ragdoll";

/// The animations and sequences of `clips`.
pub fn sequences(ir: &mut ModelIr, clips: &[Clip], report: &mut ImportReport) -> Result<(), Error> {
    let count = ("sequences", clips.len(), MAX_SEQUENCES);
    limits::check(report, count, "Remove unused actions in Blender.")?;
    for (i, clip) in (0i16..).zip(clips) {
        ir.animations.push(anim::animation(clip, &ir.bones));
        ir.sequences
            .push(anim::sequence(&clip.name, clip.known.as_ref(), i));
    }
    Ok(())
}

/// studiomdl wants at least one sequence: the bind pose, as `idle`, or by
/// a name no included model has, as it would hide that one's. Gives
/// whether it was needed.
pub fn idle(ir: &mut ModelIr) -> bool {
    if !ir.sequences.is_empty() {
        return false;
    }
    let name = match ir.include_models.is_empty() {
        true => "idle",
        false => "prybar_bind_pose",
    };
    let clip = Clip {
        name: name.into(),
        fps: anim::DEFAULT_FPS,
        frames: vec![anim::bind(&ir.bones)],
        known: None,
    };
    let at = ir.animations.len() as i16;
    ir.animations.push(anim::animation(&clip, &ir.bones));
    ir.sequences.push(anim::sequence(name, None, at));
    true
}

/// The collision model of the file's own `pieces`.
pub fn collision(
    ir: &mut ModelIr,
    (pieces, ragdoll): (Vec<Vec<physics::Triangle>>, bool),
    (record, like): (Option<&Record>, bool),
    report: &mut ImportReport,
) {
    if pieces.is_empty() {
        return;
    }
    let known = record.and_then(|r| r.mass).filter(|m| *m > 0.0);
    if known.is_none() && !like {
        let what = format!("The collision model weighs {DEFAULT_MASS} kg; set $mass in the QC");
        report.notes.push(what);
    }
    if ragdoll && !like {
        report.warn(RAGDOLL);
    }
    let mass = known.unwrap_or(DEFAULT_MASS);
    ir.physics = Some(physics::model(pieces, &ir.bones, mass));
}

/// Takes `$staticprop` off a model that moves: studiomdl would compile
/// one still frame of it.
pub fn moving(ir: &mut ModelIr, report: &mut ImportReport) {
    let far = |a: &[f32], b: &[f32]| a.iter().zip(b).any(|(x, y)| (x - y).abs() > 1e-3);
    let pose = |a: &Pose, b: &Pose| {
        // A turn and its negative are the same.
        let turned = b.quat.map(|c| -c);
        far(&a.position, &b.position) || (far(&a.quat, &b.quat) && far(&a.quat, &turned))
    };
    let moves = |a: &Animation| {
        // Not frame by frame: a slow slide moves too little in each.
        let first = a.frames.first().into_iter().flatten().cycle();
        let mut pairs = first.zip(a.frames.iter().flatten());
        pairs.any(|(a, b)| pose(a, b))
    };
    if ir.flags & STATIC_PROP != 0 && ir.animations.iter().any(moves) {
        ir.flags &= !STATIC_PROP;
        let what = "The model is no $staticprop any more, as it has an animation that moves";
        report.notes.push(what.into());
    }
}
