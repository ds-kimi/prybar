use glam::Quat;
use prybar_mdl::ir::{ModelIr, Pose};
use prybar_scene::pose;
use serde_json::{json, Value};

use crate::buffer::Builder;

/// Channels and samplers of one animation under construction.
#[derive(Default)]
struct Lists {
    samplers: Vec<Value>,
    channels: Vec<Value>,
    /// Key times, written on first use so a sequence whose channels
    /// are all constant leaves no unused accessor.
    times: Vec<f32>,
    input: Option<usize>,
    /// The first and last key time, for channels that never change:
    /// two keys keep the clip as long as the sequence.
    ends: Option<usize>,
}

/// Sequence `seq` as one glTF animation, keyed at each stored frame
/// (time = frame / fps) with linear interpolation. A channel that never
/// changes is keyed at the first and last time only. `None` when the
/// sequence has no frames.
pub fn sequence(ir: &ModelIr, seq: usize, bones: &[usize], buf: &mut Builder) -> Option<Value> {
    // `frame` gives every stored frame, so a stored one means a key.
    let anim = pose::animation(ir, seq).filter(|a| !a.frames.is_empty())?;
    let (fps, post) = (pose::rate(anim), pose::layer(ir, seq) == Some(true));
    let frames: Vec<Vec<Pose>> = (0..anim.frames.len().min(pose::MAX_FRAMES))
        .filter_map(|f| pose::frame(&ir.bones, anim, f, post))
        .collect();
    let times = (0..frames.len()).map(|f| f as f32 / fps).collect();
    let mut lists = Lists {
        times,
        ..Lists::default()
    };
    for (b, &node) in bones.iter().enumerate() {
        for (path, values, width) in
            bone(&frames, b, ir.bones.get(b).map_or([0.0; 3], |x| x.position))
        {
            channel(&mut lists, (node, path), (&values, width), buf);
        }
    }
    Some(json!({
        "name": ir.sequences[seq].name, "samplers": lists.samplers, "channels": lists.channels,
        "extras": { "fps": fps, "frames": frames.len() },
    }))
}

/// Translation and rotation keys of bone `b` over `frames`. glTF
/// rejects NaN; a broken stored position component falls back to the
/// bind one, as the viewport holds it.
fn bone(frames: &[Vec<Pose>], b: usize, bind: [f32; 3]) -> [(&'static str, Vec<f32>, usize); 2] {
    let at = |f: &Vec<Pose>| f.get(b).copied().unwrap_or_default();
    let fix = |c: usize, x: f32| [x, bind[c], 0.0].into_iter().find(|v| v.is_finite());
    let t = frames
        .iter()
        .flat_map(|f| (0..3).map(move |c| fix(c, at(f).position[c])));
    let t = t.map(Option::unwrap_or_default);
    let r = rotations(frames.iter().map(|f| at(f).quat));
    [("translation", t.collect(), 3), ("rotation", r, 4)]
}

/// Unit quaternions, each flipped onto the same hemisphere as the one
/// before: the same rotation, but importers that interpolate components
/// (Blender) no longer spin the long way round between keys.
fn rotations(quats: impl Iterator<Item = [f32; 4]>) -> Vec<f32> {
    let mut out = Vec::new();
    let mut prev = Quat::IDENTITY;
    for q in quats {
        let q = Quat::from_array(q);
        // `pose::sample` gives unit quats; renormalize so the validator's
        // unit check holds after f32 rounding. Broken ones are identity.
        let len = q.length_squared();
        let mut q = if q.is_finite() && len.is_finite() && len > 1e-8 {
            q.normalize()
        } else {
            Quat::IDENTITY
        };
        if q.dot(prev) < 0.0 {
            q = -q;
        }
        prev = q;
        out.extend(q.to_array());
    }
    out
}

/// One sampler and its channel. `values` holds `width` floats per key.
fn channel(
    lists: &mut Lists,
    (node, path): (usize, &str),
    (values, width): (&[f32], usize),
    buf: &mut Builder,
) {
    let first = values.get(..width).unwrap_or_default();
    let constant = values.chunks_exact(width).all(|k| k == first);
    let kind = if width == 3 { "VEC3" } else { "VEC4" };
    let ends = [0.0, lists.times.last().copied().unwrap_or_default()];
    let doubled = [first, first].concat();
    let (slot, keys, data) = if constant && lists.times.len() > 2 {
        (&mut lists.ends, &ends[..], &doubled[..])
    } else {
        (&mut lists.input, &lists.times[..], values)
    };
    let input = *slot.get_or_insert_with(|| buf.keys(keys, (1, "SCALAR"), true));
    let output = buf.keys(data, (width, kind), false);
    let sampler = lists.samplers.len();
    lists
        .samplers
        .push(json!({ "input": input, "output": output, "interpolation": "LINEAR" }));
    lists
        .channels
        .push(json!({ "sampler": sampler, "target": { "node": node, "path": path } }));
}
