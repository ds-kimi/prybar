use glam::DVec4;

use super::part::{Part, Tracks};
use super::rig::Rig;
use super::track::Track;
use crate::read::{Animation, Channel, Doc};
use crate::report::ImportReport;
use crate::space::local;
use crate::Error;

const SCALED: &str = "scales bones, which Source cannot do; the scale was left out";
const OBJECTS: &str = "moves objects that are not bones, which Source cannot do. Bind them to a \
     bone and animate that";
const SHAPES: &str = "animates shape keys, which Source does with flex controllers; that part was \
     left out";
const STILL: &str = "moves no bone and was left out";
/// How far a scale may be off and still be an exporter's rounding.
const SAME: f64 = 1e-3;

/// The channels of one animation that pose the skeleton.
pub struct Moves<'a> {
    pub tracks: Tracks<'a>,
    /// First and last key. Blender starts most actions at frame 1, so a
    /// clip begins at its first key, not at zero.
    pub ends: (f64, f64),
}

/// Reads the channels of `anim`; `None`, with a warning, when it moves
/// no bone.
pub fn open<'a>(
    doc: &'a Doc,
    anim: &Animation,
    rig: &Rig<'_>,
    report: &mut ImportReport,
) -> Result<Option<Moves<'a>>, Error> {
    let mut tracks = Tracks::new();
    for channel in &anim.channels {
        if channel.target.path == "weights" {
            report.warn(format!("Animation {:?} {SHAPES}", anim.name));
        }
        let Some((node, part, track)) = track(doc, anim, channel)? else {
            continue;
        };
        let holds = rig.holds(node);
        let why = if holds { SCALED } else { OBJECTS };
        if (part == Part::Scale || !holds) && leaves(doc, (node, part), &track) {
            report.warn(format!("Animation {:?} {why}", anim.name));
        }
        if holds {
            tracks.entry(node).or_default()[part as usize] = Some(track);
        }
    }
    if tracks.is_empty() {
        report.warn(format!("Animation {:?} {STILL}", anim.name));
        return Ok(None);
    }
    let ends = ends(&tracks).ok_or_else(|| Error::invalid("a key time is broken"))?;
    Ok(Some(Moves { tracks, ends }))
}

/// The first and the last key of all of them.
fn ends(tracks: &Tracks<'_>) -> Option<(f64, f64)> {
    let mut out = (f64::INFINITY, f64::NEG_INFINITY);
    for track in tracks.values().flatten().flatten() {
        let (first, last) = track.ends()?;
        out = (out.0.min(first), out.1.max(last));
    }
    Some(out)
}

/// The node a channel moves, how, and its keys; `None` when it says
/// nothing about any node's place.
fn track<'a>(
    doc: &'a Doc,
    anim: &Animation,
    channel: &Channel,
) -> Result<Option<(usize, Part, Track<'a>)>, Error> {
    let node = channel.target.node.filter(|&n| n < doc.gltf.nodes.len());
    let (Some(part), Some(node)) = (Part::named(&channel.target.path), node) else {
        return Ok(None);
    };
    let sampler = anim.samplers.get(channel.sampler);
    let sampler = sampler.ok_or_else(|| Error::invalid("a channel has no sampler"))?;
    let track = Track::open(doc, sampler, part == Part::Turn)?;
    Ok(track.map(|track| (node, part, track)))
}

/// Whether a channel takes its node away from where the file shows it.
/// Looks at a few moments only: exporters write such channels by the
/// thousand, nearly all of them constant.
fn leaves(doc: &Doc, (node, part): (usize, Part), track: &Track<'_>) -> bool {
    const LOOKS: u32 = 16;
    let (size, turn, at) = local(&doc.gltf.nodes[node]).to_scale_rotation_translation();
    let rest = match part {
        Part::Move => at.extend(0.0),
        Part::Turn => turn.into(),
        Part::Scale => size.extend(0.0),
    };
    let (first, last) = track.ends().unwrap_or_default();
    let look = |i| track.at(first + (last - first) * f64::from(i) / f64::from(LOOKS));
    let mut seen = (0..=LOOKS).filter_map(look);
    // q and -q are the same turn; for the others this changes nothing.
    let near = |v: DVec4| {
        v.distance(rest).min(match part {
            Part::Turn => v.distance(-rest),
            _ => f64::INFINITY,
        })
    };
    seen.any(|v| near(v) > SAME * rest.length().max(1.0))
}
