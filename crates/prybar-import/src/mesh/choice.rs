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
    for (level, (_, nodes)) in levels.iter().enumerate() {
        for &mesh in *nodes {
            node::add(cx, mesh, (level, levels.len()), &mut buckets)?;
        }
    }
    let switches = levels.iter().map(|l| switch(record, l.0));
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

/// Distance LOD `n` takes over at: the recorded one, else 10 per level.
fn switch(record: Option<&Record>, n: usize) -> f32 {
    let known = record.and_then(|r| r.lods.get(n)).copied();
    known.unwrap_or(n as f32 * 10.0)
}

/// The LODs to build, `(number, mesh nodes)`. Without a full-detail mesh
/// the best one left is the reference. Empty for a blank choice.
fn levels<'c>(
    cx: &mut Context<'_>,
    label: &str,
    choice: &'c Choice,
) -> Result<Vec<(usize, &'c [usize])>, Error> {
    let all = choice.levels.iter().map(|(n, nodes)| (*n, &nodes[..]));
    let out: Vec<_> = all.skip_while(|l| l.1.is_empty()).collect();
    if let Some((n, _)) = out.first().filter(|l| l.0 > 0) {
        cx.report
            .warn(format!("{label} has no LOD 0 mesh; its LOD {n} is used"));
    }
    if out.len() > MAX_LODS {
        let count = out.len();
        let why = format!("{label} has {count} LODs, Source allows {MAX_LODS}");
        return Err(Error::Limit(why));
    }
    Ok(out)
}
