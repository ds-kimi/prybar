use prybar_gltf::convention::Record;
use prybar_mdl::ir::SubModel;

use super::{bucket, node, Context};
use crate::body::Choice;
use crate::limits::{MAX_LODS, MAX_VERTICES};
use crate::Error;

/// Reads the choice's meshes. `part` names its body part in messages.
pub fn build(
    cx: &mut Context<'_>,
    part: &str,
    choice: &Choice,
    record: Option<&Record>,
) -> Result<SubModel, Error> {
    let label = format!("{part}/{}", choice.name);
    let levels = levels(cx, &label, choice)?;
    let mut buckets = Vec::new();
    for (level, nodes) in levels.iter().enumerate() {
        for &mesh in *nodes {
            node::add(cx, mesh, (level, levels.len()), &mut buckets)?;
        }
    }
    let switches = (0..levels.len()).map(|n| switch(record, n));
    let mut switches: Vec<f32> = switches.collect();
    if !levels.is_empty() && buckets.iter().all(|b| b.lods[0].is_empty()) {
        cx.report.warn(format!(
            "{label} has no triangles; it became a blank choice"
        ));
        buckets.clear();
        switches.clear();
    }
    bucket::finish(choice.name.clone(), buckets, &switches).ok_or_else(|| {
        Error::Limit(format!(
            "{label} has more than {MAX_VERTICES} vertices, which Source does not allow. Split it \
             into several objects, each becomes its own body part"
        ))
    })
}

/// Distance LOD `n` takes over at: the recorded one, else 10 past the
/// level before it. A shadow LOD (negative) is no distance to go on from.
fn switch(record: Option<&Record>, n: usize) -> f32 {
    let known = record.map_or(&[][..], |r| &r.lods);
    let last = known.iter().copied().fold(0.0, f32::max);
    let past = (n + 1).saturating_sub(known.len().max(1));
    known.get(n).copied().unwrap_or(last + past as f32 * 10.0)
}

/// The mesh nodes of each LOD, LOD 0 first. `$lod` counts levels for the
/// whole model, so a level this choice lacks repeats the one before it
/// (LOD 0 the one after). Empty for a blank choice.
fn levels<'c>(
    cx: &mut Context<'_>,
    label: &str,
    choice: &'c Choice,
) -> Result<Vec<&'c [usize]>, Error> {
    let first = choice.levels.iter().find(|l| !l.1.is_empty());
    let (Some((n, mut nodes)), Some((&last, _))) = (first, choice.levels.last_key_value()) else {
        return Ok(Vec::new());
    };
    if *n > 0 {
        cx.report
            .warn(format!("{label} has no LOD 0 mesh; its LOD {n} is used"));
    }
    if last >= MAX_LODS {
        let why = format!("{label} has a LOD {last}, Source allows {MAX_LODS} levels, 0 included");
        return Err(Error::Limit(why));
    }
    let mut out = Vec::new();
    for level in 0..=last {
        nodes = choice
            .levels
            .get(&level)
            .filter(|_| level > *n)
            .unwrap_or(nodes);
        out.push(&nodes[..]);
    }
    Ok(out)
}
