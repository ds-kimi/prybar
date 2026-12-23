use glam::Vec3;
use prybar_gltf::convention::Record;
use prybar_mdl::ir::ModelIr;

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

/// studiomdl wants at least one sequence: the bind pose, as `idle`. Gives
/// whether it was needed.
pub fn idle(ir: &mut ModelIr) -> bool {
    if !ir.sequences.is_empty() {
        return false;
    }
    let clip = Clip {
        name: "idle".into(),
        fps: anim::DEFAULT_FPS,
        frames: vec![anim::bind(&ir.bones)],
        known: None,
    };
    let at = ir.animations.len() as i16;
    ir.animations.push(anim::animation(&clip, &ir.bones));
    ir.sequences.push(anim::sequence("idle", None, at));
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

/// The lighting origin, when the export did not record it: between the
/// ends of the reference meshes, where studiomdl puts it when a QC does
/// not say.
pub fn center(ir: &mut ModelIr, record: Option<&Record>) {
    if record.is_some_and(|r| r.illum_position.is_some()) {
        return;
    }
    let models = ir.body_parts.iter().flat_map(|p| &p.models);
    let at = models
        .flat_map(|m| &m.vertices)
        .map(|v| Vec3::from_array(v.position));
    let ends = at.fold(None, |ends: Option<(Vec3, Vec3)>, p| {
        let (low, high) = ends.unwrap_or((p, p));
        Some((low.min(p), high.max(p)))
    });
    ir.illum_position = ends.map_or([0.0; 3], |(low, high)| low.midpoint(high).to_array());
}
