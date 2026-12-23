use prybar_mdl::ir::SubModel;

use super::{bucket, node, Context};
use crate::body::Choice;
use crate::limits::{MAX_LODS, MAX_VERTICES};
use crate::Error;

/// Reads the choice's meshes. `part` names its body part in messages,
/// `distances` holds the switch point of each LOD of the model.
pub fn build(
    cx: &mut Context<'_>,
    part: &str,
    choice: &Choice,
    distances: &[f32],
) -> Result<SubModel, Error> {
    let label = format!("{part}/{}", choice.name);
    let levels = levels(cx, &label, choice, distances.len())?;
    let mut buckets = Vec::new();
    for (level, nodes) in levels.iter().enumerate() {
        for &mesh in *nodes {
            node::add(cx, mesh, (level, levels.len()), &mut buckets)?;
        }
    }
    let switches = distances.iter().take(levels.len());
    let mut switches: Vec<f32> = switches.copied().collect();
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

/// The mesh nodes of each LOD, LOD 0 first. `$lod` counts levels for the
/// whole model, `count` of them, so a level this choice lacks repeats the
/// one before it (LOD 0 the one after): studiomdl would go back to LOD 0.
/// Empty for a blank choice.
fn levels<'c>(
    cx: &mut Context<'_>,
    label: &str,
    choice: &'c Choice,
    count: usize,
) -> Result<Vec<&'c [usize]>, Error> {
    let first = choice.levels.iter().find(|l| !l.1.is_empty());
    let (Some((n, mut nodes)), Some((&last, _))) = (first, choice.levels.last_key_value()) else {
        return Ok(Vec::new());
    };
    if *n > 0 {
        cx.report
            .warn(format!("{label} has no LOD 0 mesh; its LOD {n} is used"));
    }
    let mut out = Vec::new();
    for level in 0..=end(label, last, count)? {
        nodes = choice
            .levels
            .get(&level)
            .filter(|_| level > *n)
            .unwrap_or(nodes);
        out.push(&nodes[..]);
    }
    Ok(out)
}

/// The last level of a choice whose own is `last`, in a model of `count`.
fn end(label: &str, last: usize, count: usize) -> Result<usize, Error> {
    if last >= MAX_LODS {
        let why = format!("{label} has a LOD {last}, Source allows {MAX_LODS} levels, 0 included");
        return Err(Error::Limit(why));
    }
    // Without LODs of its own it is LOD 0 all the way anyway.
    Ok(match last {
        0 => 0,
        _ => last.max(count.saturating_sub(1)),
    })
}
