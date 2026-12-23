use prybar_gltf::convention::{Names, Record, RecordedSequence};
use prybar_mdl::ir::Pose;
use std::collections::HashSet;

use super::sampled::frames;
use super::{channels, Rig, DEFAULT_FPS};
use crate::body::Plain;
use crate::limits::MAX_POSES;
use crate::read::{Animation, Doc};
use crate::report::ImportReport;
use crate::Error;

const SHARED: &str = "come from the models named by $includemodel and were left there";

/// Over any real one; a hostile rate would only waste time.
const MAX_RATE: f32 = 1000.0;

/// One animation of the file, sampled at every Source frame.
pub struct Clip {
    pub name: String,
    pub fps: f32,
    /// Every bone relative to its parent, roots in model space.
    pub frames: Vec<Vec<Pose>>,
    /// What our export knew of it.
    pub known: Option<RecordedSequence>,
}

/// The rate a clip is read at, by name, when the record has none.
pub type Rates<'a> = &'a dyn Fn(&str) -> Option<f32>;

/// The animations that move bones. Those our export took from an
/// `$includemodel` stay in that model: the record tells, or `lost`, their
/// names when an export has no record any more.
pub fn all(
    (doc, record, lost): (&Doc, Option<&Record>, Option<&HashSet<String>>),
    mut rig: Rig<'_>,
    rates: Rates<'_>,
    report: &mut ImportReport,
) -> Result<Vec<Clip>, Error> {
    let recorded = record.map_or(&[][..], |r| &r.sequences);
    let raw = doc.gltf.animations.iter().map(|a| a.name.as_str());
    let plain = Plain::new(raw, recorded.iter().map(|s| s.name.clone()).collect());
    let (mut names, mut shared, mut room) = (Names::default(), 0, MAX_POSES);
    let mut out = Vec::new();
    for anim in &doc.gltf.animations {
        let name = plain.name(&anim.name);
        let known = recorded.iter().find(|s| s.name == name);
        if included(name, known, lost) {
            shared += 1;
            continue;
        }
        let rate = known.map(|k| k.fps).or_else(|| rates(name));
        let clip = one((doc, anim), (&mut rig, &mut room), rate, report)?;
        let Some(mut clip) = clip else { continue };
        clip.name = names.unique(name, "sequence");
        clip.known = known.cloned();
        out.push(clip);
    }
    let shared = (shared > 0).then(|| format!("{shared} animations {SHARED}"));
    report.notes.extend(shared);
    resized(&out, report);
    Ok(out)
}

fn included(name: &str, known: Option<&RecordedSequence>, lost: Option<&HashSet<String>>) -> bool {
    known.is_some_and(|k| !k.include.is_empty())
        || lost.is_some_and(|l| l.contains(&name.to_ascii_lowercase()))
}

/// `anim` without its name; `None` when it moves no bone. `room` counts
/// down the poses that may still be read.
fn one(
    (doc, anim): (&Doc, &Animation),
    (rig, room): (&mut Rig<'_>, &mut usize),
    rate: Option<f32>,
    report: &mut ImportReport,
) -> Result<Option<Clip>, Error> {
    let rate = rate.filter(|r| r.is_finite() && *r > 0.0);
    let fps = rate.map_or(DEFAULT_FPS, |r| r.clamp(0.01, MAX_RATE));
    let fail = |e: Error| e.of(&format!("Animation {:?}", anim.name));
    let Some(moves) = channels::open(doc, anim, rig, report).map_err(fail)? else {
        return Ok(None);
    };
    Ok(Some(Clip {
        name: String::new(),
        fps,
        frames: frames(rig, &moves, fps, room).map_err(fail)?,
        known: None,
    }))
}

/// Says which clips are not as long as they were exported. Blender keeps
/// seconds, so a scene at another rate than the export's rounds the ends.
fn resized(clips: &[Clip], report: &mut ImportReport) {
    let was = |c: &Clip| c.known.as_ref().map_or(c.frames.len(), |k| k.frames);
    let odd: Vec<&Clip> = clips.iter().filter(|c| c.frames.len() != was(c)).collect();
    let Some(first) = odd.first() else {
        return;
    };
    let (name, before, now) = (&first.name, was(first), first.frames.len());
    let more = match odd.len() {
        1 => String::new(),
        n => format!(" ({} more changed length too)", n - 1),
    };
    report.warn(format!(
        "Animation {name:?} was {before} frames and is now {now}{more}. If you did not mean \
         that, check the scene's frame rate in Blender"
    ));
}
